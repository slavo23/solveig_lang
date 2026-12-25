//! Stack virtual machine state and execution entry points.
//! Child modules own call handling, dispatch, garbage collection, and IO actions.

use crate::bytecode::{
    BytecodeError, BytecodeProgram, Instr, VerifiedBytecodeProgram, lower_to_bytecode,
};
use crate::display::DisplayValue;
use crate::heap::{ChanId, Heap, HeapObject, ManagedAllocationError};
use crate::random::RandomSeeder;
use crate::values::{BoolCache, Continuation, NullaryCtorCache, Value};
use solveig_ast::ast::CtorRuntimeInfo;
use solveig_base::FxHashMap;
use solveig_lower::closure_ir::CCProgram;
use std::collections::VecDeque;
use std::fmt;
use std::io::IsTerminal;
use std::io::{BufRead, Cursor, Write};
use std::ops::{Deref, DerefMut};
use std::path::Path;
use std::sync::mpsc;
use std::thread;

mod call;
mod channel;
mod dispatch;
mod gc;
mod http;
mod interruption;
mod invoke;
mod io;
mod io_os;
mod io_resume;
mod io_unwind;
mod io_values;
mod io_worker;
mod process;
mod scheduler;
mod socket;
#[cfg(test)]
mod tests;
mod timer;

use io_worker::{IoResult, IoSubsystem};
pub use process::ProcessId;
use process::ProcessTable;
use scheduler::{evaluate_entry, process_is_terminal};
#[cfg(test)]
use scheduler::{perform_process_io, run};
pub use timer::Deadline;
use timer::TimerQueue;

const DEFAULT_REDUCTIONS: u32 = 4_096;
const DEFAULT_STACK_LIMIT: usize = 16_777_216;
const DEFAULT_MANAGED_HEAP_LIMIT_BYTES: usize = 256 * 1024 * 1024;
const DEFAULT_PROCESS_LIMIT: usize = 65_536;
const DEFAULT_SCHEDULER_MEMORY_LIMIT: usize = 256 * 1024 * 1024;

struct CapturedStream(mpsc::Sender<Vec<u8>>);

struct OwnedHostStreams {
    stdin: Box<dyn BufRead + Send>,
    stdout: Box<dyn Write + Send>,
    stderr: Box<dyn Write + Send>,
    terminal_outputs: (bool, bool),
}

fn captured_stream() -> (CapturedStream, mpsc::Receiver<Vec<u8>>) {
    let (sender, receiver) = mpsc::channel();
    (CapturedStream(sender), receiver)
}

fn captured_bytes(receiver: &mpsc::Receiver<Vec<u8>>) -> Vec<u8> {
    receiver.try_iter().flatten().collect()
}

impl Write for CapturedStream {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0
            .send(bytes.to_vec())
            .map_err(|_disconnected| std::io::Error::other("captured output was disconnected"))?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
/// One green thread's instruction position and private execution stacks.
pub struct Process {
    pub id: ProcessId,
    chunk: usize,
    pc: usize,
    frame_base: usize,
    stack: Vec<Value>,
    continuations: Vec<Continuation>,
    binding_buffer: Vec<Value>,
    pub(crate) temporary_roots: Vec<Value>,
    io_current: Option<Value>,
    io_result: Option<IoResult>,
    channel_result: Option<ChannelResult>,
    timer_result: Option<Deadline>,
    pending_defect: Option<RuntimeError>,
    interrupted: Option<Interruption>,
    mask_depth: u32,
    status: ProcStatus,
    reductions_left: u32,
}

/// A resumable bytecode frame exposed in current-to-oldest-caller order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProcessFrame {
    pub chunk: usize,
    pub pc: usize,
    pub frame_base: usize,
}

/// Shared state that outlives every individual interpreter step.
pub struct Runtime {
    program: VerifiedBytecodeProgram,
    instructions: Vec<Vec<Instr>>,
    heap: Heap,
    globals: Vec<GlobalSlot>,
    evaluated_globals: Vec<Value>,
    nullary_ctors: NullaryCtorCache,
    bools: BoolCache,
    processes: ProcessTable,
    run_queue: VecDeque<ProcessId>,
    io: IoSubsystem,
    channel_waiters: FxHashMap<ChanId, ChannelWaiters>,
    timers: TimerQueue,
    random_seeder: RandomSeeder,
    reduction_budget: u32,
    stack_limit: usize,
    managed_heap_limit_bytes: usize,
    process_limit: usize,
    scheduler_memory_limit: usize,
}

enum GlobalSlot {
    Thunk {
        chunk: usize,
    },
    Evaluating {
        owner: ProcessId,
        waiters: Vec<ProcessId>,
    },
    Evaluated(Value),
    Failed(RuntimeError),
}

#[derive(Default)]
struct ChannelWaiters {
    senders: VecDeque<(ProcessId, Value)>,
    receivers: VecDeque<ProcessId>,
}

#[derive(Clone, Copy)]
enum ChannelResult {
    Value(Value),
    Closed,
}

/// Identifies the asynchronous reason a process must unwind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interruption {
    Killed,
}

/// The host status requested by a Solveig program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExitStatus(i64);

impl ExitStatus {
    /// Represents ordinary successful completion.
    pub const SUCCESS: Self = Self(0);

    pub(crate) fn new(code: i64) -> Self {
        Self(code)
    }

    /// Returns the full Solveig status before host narrowing.
    pub fn code(self) -> i64 {
        self.0
    }

    /// Reports whether this status denotes success.
    pub fn is_success(self) -> bool {
        self.0 == 0
    }

    /// Narrows the status to the host process API's 32-bit representation.
    pub fn host_code(self) -> i32 {
        let modulus = i64::from(u32::MAX) + 1;
        let low_bits = u32::try_from(self.0.rem_euclid(modulus))
            .unwrap_or_else(|_| solveig_base::ice!("32-bit remainder exceeded u32"));
        i32::from_ne_bytes(low_bits.to_ne_bytes())
    }
}

/// Describes whether a process may run or why it has stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcStatus {
    Runnable,
    Running,
    Blocked(BlockReason),
    Finished(Value),
    Failed(RuntimeError),
    Interrupted(Interruption),
    Exited(ExitStatus),
}

/// Describes the resource that prevents a process from running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockReason {
    Io(RequestId),
    Blackhole(GlobalIndex),
    Chan(ChanId),
    Timer(Deadline),
}

/// Identifies one request submitted to the runtime IO subsystem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RequestId(u32);

/// Identifies one explicitly managed TCP or UDP resource in the runtime side table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SocketId(u64);

/// Identifies one scoped child-process resource in the runtime side table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChildProcessId(u64);

/// Identifies one global slot in the runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlobalIndex(usize);

enum GlobalEval {
    Evaluated(Value),
    Entered,
    Blocked,
}

/// Reports why one interpreter step returned to its scheduler.
///
/// This mirrors GHC's scheduler return reasons; see the AOSA GHC runtime
/// chapter and the header of GHC's `rts/Schedule.c`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepOutcome {
    Yielded,
    Blocked,
    Finished(Value),
    Failed(RuntimeError),
    Interrupted(Interruption),
    Exited(ExitStatus),
}

pub(crate) struct Interpreter<'a> {
    pub(crate) process: &'a mut Process,
    pub(crate) program: &'a BytecodeProgram,
    instructions: &'a mut [Vec<Instr>],
    pub(crate) heap: &'a mut Heap,
    globals: &'a mut Vec<GlobalSlot>,
    evaluated_globals: &'a mut [Value],
    pub(crate) nullary_ctors: &'a mut NullaryCtorCache,
    pub(crate) bools: &'a mut BoolCache,
    inactive_processes: &'a mut ProcessTable,
    run_queue: &'a mut VecDeque<ProcessId>,
    io: &'a mut IoSubsystem,
    channel_waiters: &'a mut FxHashMap<ChanId, ChannelWaiters>,
    timers: &'a mut TimerQueue,
    random_seeder: &'a mut RandomSeeder,
    reduction_budget: u32,
    stack_limit: usize,
    managed_heap_limit_bytes: usize,
    process_limit: usize,
    scheduler_memory_limit: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InvokeMode {
    Call,
    HaltCall,
    TailCall,
}

impl Process {
    fn new(id: ProcessId, reduction_budget: u32) -> Self {
        Self {
            id,
            chunk: 0,
            pc: 0,
            frame_base: 0,
            stack: Vec::new(),
            continuations: Vec::new(),
            binding_buffer: Vec::new(),
            temporary_roots: Vec::new(),
            io_current: None,
            io_result: None,
            channel_result: None,
            timer_result: None,
            pending_defect: None,
            interrupted: None,
            mask_depth: 0,
            status: ProcStatus::Runnable,
            reductions_left: reduction_budget,
        }
    }

    fn record_outcome(&mut self, outcome: &StepOutcome) {
        self.status = match outcome {
            StepOutcome::Yielded => ProcStatus::Runnable,
            StepOutcome::Blocked => match &self.status {
                ProcStatus::Blocked(reason) => ProcStatus::Blocked(*reason),
                ProcStatus::Runnable
                | ProcStatus::Running
                | ProcStatus::Finished(_)
                | ProcStatus::Failed(_)
                | ProcStatus::Interrupted(_)
                | ProcStatus::Exited(_) => {
                    solveig_base::ice!("blocked step returned without a block reason")
                }
            },
            StepOutcome::Finished(value) => ProcStatus::Finished(*value),
            StepOutcome::Failed(error) => ProcStatus::Failed(error.clone()),
            StepOutcome::Interrupted(interruption) => ProcStatus::Interrupted(*interruption),
            StepOutcome::Exited(status) => ProcStatus::Exited(*status),
        };
    }

    /// Walks the suspended process's active bytecode frames without mutating it.
    pub fn frames(&self) -> impl Iterator<Item = ProcessFrame> + '_ {
        let current = ProcessFrame {
            chunk: self.chunk,
            pc: self.pc,
            frame_base: self.frame_base,
        };

        std::iter::once(current).chain(self.continuations.iter().rev().filter_map(|continuation| {
            match continuation {
                Continuation::CallerFrame {
                    chunk,
                    pc,
                    frame_base,
                }
                | Continuation::PublishGlobalThenResume {
                    chunk,
                    pc,
                    frame_base,
                    ..
                } => Some(ProcessFrame {
                    chunk: *chunk,
                    pc: *pc,
                    frame_base: *frame_base,
                }),
                Continuation::Halt
                | Continuation::PublishGlobalThenHalt { .. }
                | Continuation::IoBind(_)
                | Continuation::IoCatch(_)
                | Continuation::IoCatchDefect(_)
                | Continuation::IoFinally(_)
                | Continuation::IoRestore(_)
                | Continuation::IoRestoreDefect(_)
                | Continuation::IoRestoreMask(_)
                | Continuation::IoRestoreInterruption { .. }
                | Continuation::IoRestoreExit { .. } => None,
            }
        }))
    }

    fn retained_execution_bytes(&self) -> usize {
        self.stack
            .capacity()
            .saturating_mul(std::mem::size_of::<Value>())
            .saturating_add(
                self.continuations
                    .capacity()
                    .saturating_mul(std::mem::size_of::<Continuation>()),
            )
            .saturating_add(
                self.binding_buffer
                    .capacity()
                    .saturating_mul(std::mem::size_of::<Value>()),
            )
            .saturating_add(
                self.temporary_roots
                    .capacity()
                    .saturating_mul(std::mem::size_of::<Value>()),
            )
    }
}

impl Runtime {
    fn new(program: VerifiedBytecodeProgram) -> Self {
        Self::new_with_heap_and_reduction_budget(
            program,
            Heap::default(),
            reduction_budget_from_env(),
            IoSubsystem::inactive(),
            TimerQueue::real_time(),
        )
    }

    #[cfg(test)]
    fn new_for_test(program: BytecodeProgram) -> Self {
        Self::new(verified_test_program(program))
    }

    #[cfg(test)]
    fn new_with_io(program: BytecodeProgram, io: IoSubsystem) -> Self {
        Self::new_with_io_and_timers(verified_test_program(program), io, TimerQueue::real_time())
    }

    fn new_with_io_and_timers(
        program: VerifiedBytecodeProgram,
        io: IoSubsystem,
        timers: TimerQueue,
    ) -> Self {
        Self::new_with_heap_and_reduction_budget(
            program,
            Heap::default(),
            reduction_budget_from_env(),
            io,
            timers,
        )
    }

    fn new_with_heap_and_reduction_budget(
        program: VerifiedBytecodeProgram,
        heap: Heap,
        reduction_budget: u32,
        io: IoSubsystem,
        timers: TimerQueue,
    ) -> Self {
        let random_seeder = RandomSeeder::from_seed(timers.system_nanos());
        let max_tag = program
            .as_program()
            .constructor_arities
            .iter()
            .map(|info| info.tag as usize)
            .max()
            .unwrap_or(0);

        let globals = program
            .as_program()
            .globals
            .iter()
            .map(|global| GlobalSlot::Thunk {
                chunk: global.chunk,
            })
            .collect();
        let instructions = program
            .as_program()
            .chunks
            .iter()
            .map(|chunk| {
                chunk
                    .code
                    .iter()
                    .map(|instr| match *instr {
                        Instr::LoadGlobalCached(index) => Instr::LoadGlobal(index),
                        instr => instr,
                    })
                    .collect()
            })
            .collect();
        let evaluated_globals = vec![Value::Unit; program.as_program().globals.len()];
        let mut runtime = Self {
            program,
            instructions,
            heap,
            globals,
            evaluated_globals,
            nullary_ctors: NullaryCtorCache::new(max_tag),
            bools: BoolCache {
                true_val: Value::Unit,
                false_val: Value::Unit,
            },
            processes: ProcessTable::new(),
            run_queue: VecDeque::new(),
            io,
            channel_waiters: FxHashMap::default(),
            timers,
            random_seeder,
            reduction_budget,
            stack_limit: runtime_limit_from_env("SOLVEIG_STACK_LIMIT", DEFAULT_STACK_LIMIT),
            managed_heap_limit_bytes: runtime_limit_from_env(
                "SOLVEIG_MANAGED_HEAP_LIMIT_BYTES",
                DEFAULT_MANAGED_HEAP_LIMIT_BYTES,
            ),
            process_limit: runtime_limit_from_env("SOLVEIG_PROCESS_LIMIT", DEFAULT_PROCESS_LIMIT),
            scheduler_memory_limit: runtime_limit_from_env(
                "SOLVEIG_SCHEDULER_MEMORY_LIMIT",
                DEFAULT_SCHEDULER_MEMORY_LIMIT,
            ),
        };
        runtime.init_nullary();
        runtime
    }

    #[cfg(test)]
    fn new_with_collection_limits_for_test(
        program: BytecodeProgram,
        nursery_slot_count: usize,
        next_major_at: usize,
    ) -> Self {
        let mut heap = Heap::default();
        heap.set_collection_limits_for_test(nursery_slot_count, next_major_at);
        Self::new_with_heap_and_reduction_budget(
            verified_test_program(program),
            heap,
            reduction_budget_from_env(),
            IoSubsystem::inactive(),
            TimerQueue::real_time(),
        )
    }

    fn allocate_process(&mut self) -> ProcessId {
        allocate_process_in(
            &mut self.processes,
            &mut self.run_queue,
            self.reduction_budget,
            None,
            0,
        )
    }

    fn take_process(&mut self, id: ProcessId) -> Process {
        self.processes.take(id)
    }

    fn restore_process(&mut self, process: Process) {
        self.processes.restore(process);
    }

    fn retire_process(&mut self, id: ProcessId) {
        let process = self.processes.remove(id);
        if !process_is_terminal(&process.status) {
            solveig_base::ice!("attempted to retire a live process")
        }
    }

    fn reclaim_terminal_processes_except(&mut self, preserve: ProcessId) {
        let retired = self
            .processes
            .iter()
            .filter_map(|(id, process)| {
                (id != preserve && process_is_terminal(&process.status)).then_some(id)
            })
            .collect::<Vec<_>>();
        for id in retired {
            self.retire_process(id);
        }
    }

    #[cfg(test)]
    fn scheduler_retained_bytes(&self) -> usize {
        self.processes.retained_bytes().saturating_add(
            self.run_queue
                .capacity()
                .saturating_mul(std::mem::size_of::<ProcessId>()),
        )
    }

    fn record_process_outcome(&mut self, process: &mut Process, outcome: &StepOutcome) {
        process.record_outcome(outcome);
        match outcome {
            StepOutcome::Yielded => self.run_queue.push_back(process.id),
            StepOutcome::Failed(error) => {
                self.fail_owned_blackholes(process, error);
                process.io_current = None;
                process.io_result = None;
                process.timer_result = None;
                process.continuations.clear();
            }
            StepOutcome::Interrupted(_) | StepOutcome::Exited(_) => {
                process.io_current = None;
                process.io_result = None;
                process.channel_result = None;
                process.timer_result = None;
                process.continuations.clear();
            }
            StepOutcome::Blocked | StepOutcome::Finished(_) => {}
        }
    }

    fn fail_owned_blackholes(&mut self, owner: &Process, error: &RuntimeError) {
        let mut owners = vec![(owner.id, owned_globals(owner))];

        while let Some((owner_id, globals)) = owners.pop() {
            for global_index in globals {
                let Some(slot) = self.globals.get_mut(global_index.0) else {
                    solveig_base::ice!("failed process owns an out-of-bounds global blackhole");
                };
                let waiters = match slot {
                    GlobalSlot::Evaluating { owner, waiters } if *owner == owner_id => {
                        std::mem::take(waiters)
                    }
                    GlobalSlot::Evaluating { .. }
                    | GlobalSlot::Thunk { .. }
                    | GlobalSlot::Evaluated(_)
                    | GlobalSlot::Failed(_) => {
                        solveig_base::ice!("failed process lost ownership of its global blackhole")
                    }
                };
                *slot = GlobalSlot::Failed(error.clone());

                for waiter_id in waiters {
                    let waiter = self.processes.require_mut(waiter_id);
                    if waiter.status != ProcStatus::Blocked(BlockReason::Blackhole(global_index)) {
                        solveig_base::ice!(
                            "global blackhole waiter has a mismatched process status"
                        );
                    }
                    owners.push((waiter_id, owned_globals(waiter)));
                    waiter.io_current = None;
                    waiter.io_result = None;
                    waiter.continuations.clear();
                    waiter.status = ProcStatus::Failed(error.clone());
                }
            }
        }
    }

    fn into_eval_result(self, root: Value, exit_status: ExitStatus) -> EvalResult {
        let program = self.program.into_program();
        EvalResult {
            root,
            heap: self.heap,
            constructor_arities: program.constructor_arities,
            exit_status,
        }
    }
}

impl<'a> Interpreter<'a> {
    fn new(runtime: &'a mut Runtime, process: &'a mut Process) -> Self {
        let Runtime {
            program,
            instructions,
            heap,
            globals,
            evaluated_globals,
            nullary_ctors,
            bools,
            processes,
            run_queue,
            io,
            channel_waiters,
            timers,
            random_seeder,
            reduction_budget,
            stack_limit,
            managed_heap_limit_bytes,
            process_limit,
            scheduler_memory_limit,
        } = runtime;
        Self {
            process,
            program: program.as_program(),
            instructions,
            heap,
            globals,
            evaluated_globals,
            nullary_ctors,
            bools,
            inactive_processes: processes,
            run_queue,
            io,
            channel_waiters,
            timers,
            random_seeder,
            reduction_budget: *reduction_budget,
            stack_limit: *stack_limit,
            managed_heap_limit_bytes: *managed_heap_limit_bytes,
            process_limit: *process_limit,
            scheduler_memory_limit: *scheduler_memory_limit,
        }
    }
}

fn allocate_process_in(
    processes: &mut ProcessTable,
    run_queue: &mut VecDeque<ProcessId>,
    reduction_budget: u32,
    io_action: Option<Value>,
    mask_depth: u32,
) -> ProcessId {
    let id = processes.allocate(reduction_budget, io_action, mask_depth);
    run_queue.push_back(id);
    id
}

impl Deref for Interpreter<'_> {
    type Target = Process;

    fn deref(&self) -> &Self::Target {
        self.process
    }
}

impl DerefMut for Interpreter<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.process
    }
}

impl From<RuntimeError> for StepOutcome {
    fn from(error: RuntimeError) -> Self {
        Self::Failed(error)
    }
}

fn owned_globals(process: &Process) -> Vec<GlobalIndex> {
    process
        .continuations
        .iter()
        .filter_map(|continuation| match continuation {
            Continuation::PublishGlobalThenHalt { global_index }
            | Continuation::PublishGlobalThenResume { global_index, .. } => {
                Some(GlobalIndex(*global_index))
            }
            Continuation::Halt
            | Continuation::CallerFrame { .. }
            | Continuation::IoBind(_)
            | Continuation::IoCatch(_)
            | Continuation::IoCatchDefect(_)
            | Continuation::IoFinally(_)
            | Continuation::IoRestore(_)
            | Continuation::IoRestoreDefect(_)
            | Continuation::IoRestoreMask(_)
            | Continuation::IoRestoreInterruption { .. }
            | Continuation::IoRestoreExit { .. } => None,
        })
        .collect()
}

fn outcome_value(outcome: StepOutcome) -> Result<Value, RuntimeError> {
    match outcome {
        StepOutcome::Finished(value) => Ok(value),
        StepOutcome::Failed(error) => Err(error),
        StepOutcome::Interrupted(_) => Err(RuntimeError::builtin(
            "main thread was interrupted".to_string(),
        )),
        StepOutcome::Exited(_) => Err(RuntimeError::builtin(
            "program exit escaped pure evaluation".to_string(),
        )),
        StepOutcome::Yielded | StepOutcome::Blocked => {
            solveig_base::ice!("single-process execution stopped before producing a value")
        }
    }
}

fn reduction_budget_from_env() -> u32 {
    std::env::var("SOLVEIG_REDUCTIONS")
        .ok()
        .and_then(|value| value.parse().ok())
        .filter(|budget| *budget > 0)
        .unwrap_or(DEFAULT_REDUCTIONS)
}

fn timer_queue_from_env() -> TimerQueue {
    if std::env::var("SOLVEIG_SCHED_DETERMINISTIC").is_ok_and(|value| value == "1") {
        TimerQueue::virtual_time()
    } else {
        TimerQueue::real_time()
    }
}

fn runtime_limit_from_env(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .filter(|limit| *limit > 0)
        .unwrap_or(default)
}

#[cfg(test)]
fn verified_test_program(program: BytecodeProgram) -> VerifiedBytecodeProgram {
    program
        .into_verified()
        .expect("VM test bytecode should satisfy the execution boundary")
}

pub struct EvalResult {
    root: Value,
    heap: Heap,
    constructor_arities: Vec<CtorRuntimeInfo>,
    exit_status: ExitStatus,
}

pub struct IoEvalResult {
    pub result: EvalResult,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeError {
    pub code: u16,
    pub message: String,
    defect: Option<DefectKind>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DefectKind {
    Error(String),
    DivisionByZero,
    IntegerOverflow,
    StackExhausted,
    HeapExhausted,
    ProcessExhausted,
    SchedulerExhausted,
}

impl RuntimeError {
    fn trap(code: u16) -> Self {
        Self {
            code,
            message: crate::bytecode::trap_message(code),
            defect: None,
        }
    }

    pub(crate) fn builtin(message: String) -> Self {
        Self {
            code: 2,
            message,
            defect: None,
        }
    }

    fn invalid_bytecode(error: &BytecodeError) -> Self {
        Self {
            code: 5,
            message: error.to_string(),
            defect: None,
        }
    }

    pub(crate) fn invalid_bytecode_value(message: impl Into<String>) -> Self {
        Self {
            code: 5,
            message: format!("invalid bytecode: {}", message.into()),
            defect: None,
        }
    }

    fn cyclic_global(name: &str) -> Self {
        Self {
            code: 3,
            message: format!("cyclic global `{name}`"),
            defect: None,
        }
    }

    pub(crate) fn defect(defect: DefectKind) -> Self {
        let message = match &defect {
            DefectKind::Error(message) => format!("uncaught defect: Error {message:?}"),
            DefectKind::DivisionByZero => "uncaught defect: DivisionByZero".to_string(),
            DefectKind::IntegerOverflow => "uncaught defect: IntegerOverflow".to_string(),
            DefectKind::StackExhausted => "uncaught defect: StackExhausted".to_string(),
            DefectKind::HeapExhausted => "uncaught defect: HeapExhausted".to_string(),
            DefectKind::ProcessExhausted => "uncaught defect: ProcessExhausted".to_string(),
            DefectKind::SchedulerExhausted => "uncaught defect: SchedulerExhausted".to_string(),
        };
        Self {
            code: 4,
            message,
            defect: Some(defect),
        }
    }

    pub(crate) fn defect_kind(&self) -> Option<&DefectKind> {
        self.defect.as_ref()
    }

    pub(crate) fn restored_defect(rendered: &str) -> Self {
        Self {
            code: 4,
            message: format!("uncaught defect: {rendered}"),
            defect: None,
        }
    }
}

impl From<ManagedAllocationError> for RuntimeError {
    fn from(_error: ManagedAllocationError) -> Self {
        Self::defect(DefectKind::HeapExhausted)
    }
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for RuntimeError {}

pub struct Machine;

impl Machine {
    pub fn exec(program: &CCProgram, entry_name: &str) -> Result<EvalResult, RuntimeError> {
        let bytecode = lower_to_bytecode(program);
        Self::exec_owned(bytecode, entry_name)
    }

    pub fn exec_compiled(
        program: &BytecodeProgram,
        entry_name: &str,
    ) -> Result<EvalResult, RuntimeError> {
        Self::exec_owned(program.clone(), entry_name)
    }

    fn exec_owned(program: BytecodeProgram, entry_name: &str) -> Result<EvalResult, RuntimeError> {
        let program = program
            .into_verified()
            .map_err(|error| RuntimeError::invalid_bytecode(&error))?;
        let Some(entry) = program.global_index_by_name(entry_name) else {
            return Err(RuntimeError {
                code: 0,
                message: format!("entry '{entry_name}' not found"),
                defect: None,
            });
        };

        let mut runtime = Runtime::new(program);
        let (_, outcome) = evaluate_entry(&mut runtime, entry);
        let root = outcome_value(outcome)?;

        Ok(runtime.into_eval_result(root, ExitStatus::SUCCESS))
    }

    pub fn exec_io(
        program: &CCProgram,
        entry_name: &str,
        stdin: &str,
        args: &[String],
        cwd: &Path,
    ) -> Result<IoEvalResult, RuntimeError> {
        let bytecode = lower_to_bytecode(program);
        Self::exec_owned_io(bytecode, entry_name, stdin, args, cwd)
    }

    pub fn exec_compiled_io(
        program: &BytecodeProgram,
        entry_name: &str,
        stdin: &str,
        args: &[String],
        cwd: &Path,
    ) -> Result<IoEvalResult, RuntimeError> {
        Self::exec_owned_io(program.clone(), entry_name, stdin, args, cwd)
    }

    fn exec_owned_io(
        program: BytecodeProgram,
        entry_name: &str,
        stdin: &str,
        args: &[String],
        cwd: &Path,
    ) -> Result<IoEvalResult, RuntimeError> {
        let input = Cursor::new(stdin.as_bytes().to_vec());
        let (stdout, stdout_rx) = captured_stream();
        let (stderr, stderr_rx) = captured_stream();
        let result = Self::exec_owned_io_with_streams(
            program,
            entry_name,
            OwnedHostStreams {
                stdin: Box::new(input),
                stdout: Box::new(stdout),
                stderr: Box::new(stderr),
                terminal_outputs: (false, false),
            },
            (args, cwd),
            TimerQueue::virtual_time(),
        )?;
        let stdout = captured_bytes(&stdout_rx);
        let stderr = captured_bytes(&stderr_rx);
        let stdout = String::from_utf8(stdout).map_err(|err| {
            RuntimeError::builtin(format!("captured IO output was not valid UTF-8: {err}"))
        })?;
        let stderr = String::from_utf8(stderr).map_err(|err| {
            RuntimeError::builtin(format!(
                "captured IO error output was not valid UTF-8: {err}"
            ))
        })?;

        Ok(IoEvalResult {
            result,
            stdout,
            stderr,
        })
    }

    pub fn exec_io_with_streams(
        program: &CCProgram,
        entry_name: &str,
        stdin: Box<dyn BufRead + Send>,
        stdout: Box<dyn Write + Send>,
        args: &[String],
        cwd: &Path,
    ) -> Result<EvalResult, RuntimeError> {
        let bytecode = lower_to_bytecode(program);
        let stderr = Box::new(std::io::stderr());
        Self::exec_owned_io_with_streams(
            bytecode,
            entry_name,
            OwnedHostStreams {
                stdin,
                stdout,
                stderr,
                terminal_outputs: (
                    std::io::stdout().is_terminal(),
                    std::io::stderr().is_terminal(),
                ),
            },
            (args, cwd),
            timer_queue_from_env(),
        )
    }

    pub fn exec_compiled_io_with_streams(
        program: &BytecodeProgram,
        entry_name: &str,
        stdin: Box<dyn BufRead + Send>,
        stdout: Box<dyn Write + Send>,
        args: &[String],
        cwd: &Path,
    ) -> Result<EvalResult, RuntimeError> {
        let stderr = Box::new(std::io::stderr());
        Self::exec_owned_io_with_streams(
            program.clone(),
            entry_name,
            OwnedHostStreams {
                stdin,
                stdout,
                stderr,
                terminal_outputs: (
                    std::io::stdout().is_terminal(),
                    std::io::stderr().is_terminal(),
                ),
            },
            (args, cwd),
            timer_queue_from_env(),
        )
    }

    fn exec_owned_io_with_streams(
        program: BytecodeProgram,
        entry_name: &str,
        streams: OwnedHostStreams,
        io_context: (&[String], &Path),
        timers: TimerQueue,
    ) -> Result<EvalResult, RuntimeError> {
        let program = program
            .into_verified()
            .map_err(|error| RuntimeError::invalid_bytecode(&error))?;
        let Some(entry) = program.global_index_by_name(entry_name) else {
            return Err(RuntimeError {
                code: 0,
                message: format!("entry '{entry_name}' not found"),
                defect: None,
            });
        };

        let (args, cwd) = io_context;
        thread::scope(|scope| {
            let io = IoSubsystem::start(
                scope,
                streams.stdin,
                streams.stdout,
                streams.stderr,
                streams.terminal_outputs,
                args,
                cwd,
            )?;
            let mut runtime = Runtime::new_with_io_and_timers(program, io, timers);
            let (id, outcome) = evaluate_entry(&mut runtime, entry);
            let action = outcome_value(outcome)?;
            let (root, exit_status) = scheduler::schedule_io(&mut runtime, id, action)?;

            Ok(runtime.into_eval_result(root, exit_status))
        })
    }

    pub fn dump_bytecode<P: AsRef<std::path::Path>>(
        program: &CCProgram,
        path: P,
    ) -> std::io::Result<()> {
        let bytecode = lower_to_bytecode(program);
        bytecode.dump_to_file(path)
    }
}

impl EvalResult {
    pub fn exit_status(&self) -> ExitStatus {
        self.exit_status
    }

    pub fn display(&self) -> DisplayValue<'_> {
        DisplayValue {
            root: self.root,
            heap: &self.heap,
            arities: &self.constructor_arities,
        }
    }

    pub fn as_string(&self) -> Option<&str> {
        let Value::Obj(id) = self.root else {
            return None;
        };

        match self.heap.get(id) {
            HeapObject::Str { bytes } => Some(self.heap.str_value(id, *bytes)),
            _ => None,
        }
    }
}
