//! Deterministic single-threaded scheduling for lightweight Solveig processes.

use super::*;
use crate::heap::IoAction;
use std::collections::HashSet;

pub(super) fn run(runtime: &mut Runtime, process: &mut Process) -> StepOutcome {
    if process.reductions_left == 0 {
        process.reductions_left = runtime.reduction_budget;
    }
    process.status = ProcStatus::Running;
    let result = {
        let mut interpreter = Interpreter::new(runtime, process);
        let program = interpreter.program;
        interpreter.dispatch(program)
    };
    let outcome = match result {
        Ok(value) => StepOutcome::Finished(value),
        Err(outcome) => outcome,
    };
    runtime.record_process_outcome(process, &outcome);
    outcome
}

pub(super) fn evaluate_entry(runtime: &mut Runtime, entry: usize) -> (ProcessId, StepOutcome) {
    let id = runtime.allocate_process();
    let Some(queued) = runtime.run_queue.pop_front() else {
        solveig_base::ice!("new process was not placed on the run queue");
    };
    if queued != id {
        solveig_base::ice!("run queue changed process creation order");
    }

    // The active process leaves the arena for the duration of a step so the
    // interpreter can borrow shared runtime state without interior mutability.
    let mut process = runtime.take_process(id);
    let started = {
        let mut interpreter = Interpreter::new(runtime, &mut process);
        let program = interpreter.program;
        interpreter.start_global_eval(
            program,
            entry,
            Continuation::PublishGlobalThenHalt {
                global_index: entry,
            },
        )
    };
    let outcome = match started {
        Ok(GlobalEval::Evaluated(value)) => {
            let outcome = StepOutcome::Finished(value);
            runtime.record_process_outcome(&mut process, &outcome);
            outcome
        }
        Ok(GlobalEval::Entered) => loop {
            let outcome = run(runtime, &mut process);
            if outcome != StepOutcome::Yielded {
                break outcome;
            }
            let Some(queued) = runtime.run_queue.pop_front() else {
                solveig_base::ice!("yielded process was not returned to the run queue");
            };
            if queued != id {
                solveig_base::ice!("single-process evaluation lost FIFO run-queue order");
            }
        },
        Ok(GlobalEval::Blocked) => {
            let outcome = StepOutcome::Blocked;
            runtime.record_process_outcome(&mut process, &outcome);
            outcome
        }
        Err(error) => {
            let outcome = StepOutcome::Failed(error);
            runtime.record_process_outcome(&mut process, &outcome);
            outcome
        }
    };
    runtime.restore_process(process);
    (id, outcome)
}

pub(super) fn perform_process_io(
    runtime: &mut Runtime,
    id: ProcessId,
    action: Value,
) -> StepOutcome {
    let mut process = runtime.take_process(id);
    if process.reductions_left == 0 {
        process.reductions_left = runtime.reduction_budget;
    }
    process.status = ProcStatus::Running;
    let result = {
        let mut interpreter = Interpreter::new(runtime, &mut process);
        let program = interpreter.program;
        interpreter.perform_io(program, action)
    };
    let outcome = match result {
        Ok(value) => StepOutcome::Finished(value),
        Err(outcome) => outcome,
    };
    runtime.record_process_outcome(&mut process, &outcome);
    runtime.restore_process(process);
    outcome
}

impl Interpreter<'_> {
    pub(super) fn spawn_io_process(&mut self, action: Value) -> Result<Value, RuntimeError> {
        if self.inactive_processes.len() >= self.process_limit {
            return Err(RuntimeError::defect(DefectKind::ProcessExhausted));
        }

        // Marlow et al., "Asynchronous Exceptions in Haskell" (PLDI 2001),
        // section 8: a forked computation inherits the parent's masked state,
        // allowing library code to install cleanup before explicitly unmasking.
        let id = allocate_process_in(
            self.inactive_processes,
            self.run_queue,
            self.reduction_budget,
            Some(action),
            self.mask_depth,
        );
        let retained = self
            .inactive_processes
            .retained_bytes()
            .saturating_add(self.process.retained_execution_bytes())
            .saturating_add(
                self.run_queue
                    .capacity()
                    .saturating_mul(std::mem::size_of::<ProcessId>()),
            );
        if retained > self.scheduler_memory_limit {
            let Some(queued) = self.run_queue.pop_back() else {
                solveig_base::ice!("new process was absent from the run queue")
            };
            if queued != id {
                solveig_base::ice!("new process was not the run queue tail")
            }
            self.inactive_processes.remove(id);
            return Err(RuntimeError::defect(DefectKind::SchedulerExhausted));
        }
        Ok(Value::ThreadId(id.as_u64()))
    }
}

/// Runs runnable processes until the main process completes or fails.
///
/// This follows the lightweight-thread scheduler model described by Marlow and
/// Peyton Jones in the AOSA GHC runtime chapter and by Peyton Jones, Gordon,
/// and Finne in "Concurrent Haskell": one OS thread repeatedly executes a
/// bounded process step and handles its explicit return reason.
pub(super) fn schedule_io(
    runtime: &mut Runtime,
    main: ProcessId,
    action: Value,
) -> Result<(Value, ExitStatus), RuntimeError> {
    let main_process = runtime.processes.require_mut(main);
    main_process.io_current = Some(action);
    main_process.status = ProcStatus::Runnable;
    runtime.run_queue.push_back(main);

    loop {
        let id = next_runnable(runtime)?;
        if runtime.processes.require(id).status != ProcStatus::Runnable {
            solveig_base::ice!("run queue contained a non-runnable process");
        }

        let outcome = perform_process_io(runtime, id, Value::Unit);
        let terminal = process_outcome_is_terminal(&outcome);
        match outcome {
            StepOutcome::Finished(value) => {
                if let Some(error) = unhandled_io_error(runtime, value) {
                    if id == main {
                        shutdown_siblings(runtime, main)?;
                        return Err(error);
                    }
                    report_thread_failure(runtime, id.as_u64(), &error)?;
                } else if id == main {
                    shutdown_siblings(runtime, main)?;
                    return Ok((value, ExitStatus::SUCCESS));
                }
            }
            StepOutcome::Yielded | StepOutcome::Blocked => {}
            StepOutcome::Failed(error) if id == main => {
                shutdown_siblings(runtime, main)?;
                return Err(error);
            }
            StepOutcome::Failed(error) => {
                report_thread_failure(runtime, id.as_u64(), &error)?;
            }
            StepOutcome::Interrupted(_) => {
                if id == main {
                    shutdown_siblings(runtime, main)?;
                    return Err(RuntimeError::builtin(
                        "main thread was interrupted".to_string(),
                    ));
                }
            }
            StepOutcome::Exited(status) => {
                if id == main {
                    shutdown_siblings(runtime, main)?;
                    return Ok((Value::Unit, status));
                }
            }
        }
        if id != main && terminal {
            runtime.reclaim_terminal_processes_except(main);
        }
    }
}

fn shutdown_siblings(runtime: &mut Runtime, main: ProcessId) -> Result<(), RuntimeError> {
    let mut interrupted = HashSet::new();
    loop {
        runtime.reclaim_terminal_processes_except(main);
        let live = runtime
            .processes
            .iter()
            .filter_map(|(id, process)| {
                (id != main && !process_is_terminal(&process.status)).then_some(id)
            })
            .collect::<Vec<_>>();
        if live.is_empty() {
            return Ok(());
        }
        let targets = live
            .into_iter()
            .filter(|id| interrupted.insert(*id))
            .collect::<Vec<_>>();

        if !targets.is_empty() {
            let mut main_process = runtime.take_process(main);
            {
                let mut interpreter = Interpreter::new(runtime, &mut main_process);
                for target in targets {
                    interpreter.interrupt_thread(Value::ThreadId(target.as_u64()))?;
                }
            }
            runtime.restore_process(main_process);
        }

        let id = next_runnable(runtime)?;
        let outcome = perform_process_io(runtime, id, Value::Unit);
        let terminal = process_outcome_is_terminal(&outcome);
        match outcome {
            StepOutcome::Finished(value) => {
                if let Some(error) = unhandled_io_error(runtime, value) {
                    report_thread_failure(runtime, id.as_u64(), &error)?;
                }
            }
            StepOutcome::Failed(error) => {
                report_thread_failure(runtime, id.as_u64(), &error)?;
            }
            StepOutcome::Yielded
            | StepOutcome::Blocked
            | StepOutcome::Interrupted(_)
            | StepOutcome::Exited(_) => {}
        }
        if id != main && terminal {
            runtime.reclaim_terminal_processes_except(main);
        }
    }
}

pub(super) fn process_is_terminal(status: &ProcStatus) -> bool {
    matches!(
        status,
        ProcStatus::Finished(_)
            | ProcStatus::Failed(_)
            | ProcStatus::Interrupted(_)
            | ProcStatus::Exited(_)
    )
}

fn process_outcome_is_terminal(outcome: &StepOutcome) -> bool {
    matches!(
        outcome,
        StepOutcome::Finished(_)
            | StepOutcome::Failed(_)
            | StepOutcome::Interrupted(_)
            | StepOutcome::Exited(_)
    )
}

fn unhandled_io_error(runtime: &Runtime, value: Value) -> Option<RuntimeError> {
    let Value::Obj(id) = value else {
        return None;
    };
    let HeapObject::IoAction(IoAction::Fail(error)) = runtime.heap.get(id) else {
        return None;
    };
    let error = DisplayValue {
        root: *error,
        heap: &runtime.heap,
        arities: &runtime.program.constructor_arities,
    };
    Some(RuntimeError::builtin(format!(
        "unhandled IO error: {error}"
    )))
}

/// Selects the next process without spinning when only external work remains.
/// This follows the return-reason loop in GHC's `rts/Schedule.c`: due timers
/// wake blocked processes, and a real-time scheduler waits until either an IO
/// completion or its earliest monotonic deadline.
pub(super) fn next_runnable(runtime: &mut Runtime) -> Result<ProcessId, RuntimeError> {
    loop {
        while let Some(completion) = runtime.io.try_completion()? {
            wake_io_process(runtime, completion);
        }
        wake_due_timers(runtime);

        if let Some(id) = runtime.run_queue.pop_front() {
            return Ok(id);
        }

        if runtime.timers.advance_virtual_to_next() {
            continue;
        }

        if let Some(wait) = runtime.timers.wait_until_next() {
            if runtime.io.has_wakeable_request() {
                if let Some(completion) = runtime.io.wait_completion_timeout(wait)? {
                    wake_io_process(runtime, completion);
                }
            } else {
                std::thread::sleep(wait);
            }
            continue;
        }

        if runtime.io.has_wakeable_request() {
            if let Some(completion) = runtime.io.wait_completion()? {
                wake_io_process(runtime, completion);
            }
            continue;
        }
        return Err(RuntimeError::builtin(
            "all threads are blocked forever".to_string(),
        ));
    }
}

fn wake_due_timers(runtime: &mut Runtime) {
    while let Some((deadline, process_id)) = runtime.timers.pop_due() {
        let process = runtime.processes.require_mut(process_id);
        if process.status != ProcStatus::Blocked(BlockReason::Timer(deadline)) {
            solveig_base::ice!("timer registration did not match its blocked process")
        }
        if process.timer_result.replace(deadline).is_some() {
            solveig_base::ice!("timer wakeup overwrote an unconsumed result")
        }
        process.status = ProcStatus::Runnable;
        runtime.run_queue.push_back(process_id);
    }
}

fn wake_io_process(
    runtime: &mut Runtime,
    (request, process_id, result): (RequestId, ProcessId, IoResult),
) {
    let process = runtime.processes.require_mut(process_id);
    if process.status != ProcStatus::Blocked(BlockReason::Io(request)) {
        solveig_base::ice!("IO completion did not match the blocked process request");
    }
    if process.io_result.is_some() {
        solveig_base::ice!("IO completion overwrote an unconsumed process result");
    }
    process.io_result = Some(result);
    process.status = ProcStatus::Runnable;
    runtime.run_queue.push_back(process_id);
}

fn report_thread_failure(
    runtime: &Runtime,
    thread_id: u64,
    error: &RuntimeError,
) -> Result<(), RuntimeError> {
    runtime.io.report_thread_failure(thread_id, error)
}
