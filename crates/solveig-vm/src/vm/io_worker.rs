//! Scheduler-facing IO routing, cancellation, and request/completion ownership.
//! Blocking workers, sockets, and live children exchange plain Rust data here;
//! no VM values or heap references cross the host boundary.

use super::http::{HttpFailure, HttpRequest, HttpResponse};
use super::*;
use crate::handle::{
    FIRST_FILE_HANDLE, FileMode, HandleFailure, HandleId, HandleOutput, HandleRequest, HandleTable,
};
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Cursor, Read, Write};
use std::net::ToSocketAddrs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

mod blocking;
mod request;
use blocking::worker_loop;
use request::IoWork;
pub(super) use request::{IoFailure, IoRequest, IoResult, TlsFailure};

pub(super) mod filesystem;
pub(super) mod process;
mod streaming_http_upload;
pub(super) mod streaming_process;

use filesystem::{FilesystemFailure, FilesystemRequest};
use process::{ProcessFailure, ProcessOutput, ProcessRequest, ProcessSignal};
use streaming_http_upload::StreamingHttpUpload;
use streaming_process::StreamingProcess;

use super::socket::{SocketRequest, SocketSubsystem};

// Standard streams have independent queues, four workers provide bounded
// general host concurrency, and the final scoped worker owns strict processes.
const INPUT_WORKER: usize = 0;
const STDOUT_WORKER: usize = 1;
const STDERR_WORKER: usize = 2;
const GENERAL_WORKER_START: usize = 3;
const GENERAL_WORKER_COUNT: usize = 4;
const PROCESS_WORKER: usize = GENERAL_WORKER_START + GENERAL_WORKER_COUNT;
const IO_WORKER_COUNT: usize = PROCESS_WORKER + 1;
const DETACHED_WORKER_COUNT: usize = PROCESS_WORKER;
const WORKER_SHUTDOWN_GRACE: Duration = Duration::from_millis(250);

struct WorkerHost {
    stdin: Box<dyn BufRead + Send>,
    stdout: Box<dyn Write + Send>,
    stderr: Box<dyn Write + Send>,
    terminal_outputs: (bool, bool),
}

enum IoCancellation {
    StrictProcess(mpsc::Sender<ProcessSignal>),
    StreamingProcess(ChildProcessId),
    StreamingHttpUpload(HandleId),
}

struct RequestSlot {
    owner: Option<RequestOwner>,
    worker: Option<usize>,
    cancellation: Option<IoCancellation>,
    opening_handle: Option<HandleId>,
    closing_handle: Option<HandleId>,
    closing_process: Option<StreamingProcess>,
    closing_http_upload: Option<StreamingHttpUpload>,
}

pub(super) struct IoCompletion {
    pub(super) id: RequestId,
    pub(super) result: IoResult,
}

#[derive(Clone, Copy)]
enum RequestOwner {
    Process(ProcessId),
    Cancelled,
}

pub(super) struct IoSubsystem {
    workers: Vec<mpsc::Sender<IoWork>>,
    sockets: SocketSubsystem,
    completions: mpsc::Receiver<IoCompletion>,
    completion_tx: mpsc::Sender<IoCompletion>,
    shutdowns: mpsc::Receiver<usize>,
    requests: Vec<RequestSlot>,
    streaming_processes: BTreeMap<ChildProcessId, StreamingProcess>,
    streaming_http_uploads: BTreeMap<HandleId, StreamingHttpUpload>,
    free_requests: Vec<u32>,
    next_worker: usize,
    handle_workers: BTreeMap<HandleId, usize>,
    next_child_process: u64,
    next_handle: u64,
    args: Vec<String>,
    cwd: PathBuf,
    environment: std::collections::BTreeMap<String, String>,
    program_name: String,
}

impl IoSubsystem {
    pub(super) fn inactive() -> Self {
        let (completion_tx, completions) = mpsc::channel();
        let (_shutdown_tx, shutdowns) = mpsc::channel();
        Self {
            workers: Vec::new(),
            sockets: SocketSubsystem::inactive(),
            completions,
            completion_tx,
            shutdowns,
            requests: Vec::new(),
            streaming_processes: BTreeMap::new(),
            streaming_http_uploads: BTreeMap::new(),
            free_requests: Vec::new(),
            next_worker: 0,
            handle_workers: BTreeMap::new(),
            next_child_process: 0,
            next_handle: FIRST_FILE_HANDLE,
            args: Vec::new(),
            cwd: PathBuf::new(),
            environment: std::collections::BTreeMap::new(),
            program_name: String::new(),
        }
    }

    pub(super) fn start<'scope>(
        scope: &'scope thread::Scope<'scope, '_>,
        stdin: Box<dyn BufRead + Send>,
        stdout: Box<dyn Write + Send>,
        stderr: Box<dyn Write + Send>,
        terminal_outputs: (bool, bool),
        args: &[String],
        cwd: &Path,
    ) -> Result<Self, RuntimeError> {
        let cwd = fs::canonicalize(cwd).map_err(|error| {
            RuntimeError::builtin(format!(
                "failed to resolve the runtime working directory: {error}"
            ))
        })?;
        let program_name = cwd
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("solveig")
            .to_string();
        let (completion_tx, completions) = mpsc::channel();
        let (shutdown_tx, shutdowns) = mpsc::channel();
        let mut stdin = Some(stdin);
        let mut stdout = Some(stdout);
        let mut stderr = Some(stderr);
        let sockets = SocketSubsystem::start(scope, completion_tx.clone()).map_err(|error| {
            RuntimeError::builtin(format!("failed to start socket event loop: {error}"))
        })?;
        let mut workers = Vec::with_capacity(IO_WORKER_COUNT);

        for worker_index in 0..IO_WORKER_COUNT {
            let (work_tx, work_rx) = mpsc::channel();
            let completion_tx = completion_tx.clone();
            let shutdown_tx = shutdown_tx.clone();
            let host = WorkerHost {
                stdin: if worker_index == INPUT_WORKER {
                    stdin
                        .take()
                        .unwrap_or_else(|| solveig_base::ice!("stdin acquired twice"))
                } else {
                    Box::new(Cursor::new(Vec::new()))
                },
                stdout: if worker_index == STDOUT_WORKER {
                    stdout
                        .take()
                        .unwrap_or_else(|| solveig_base::ice!("stdout acquired twice"))
                } else {
                    Box::new(io::sink())
                },
                stderr: if worker_index == STDERR_WORKER {
                    stderr
                        .take()
                        .unwrap_or_else(|| solveig_base::ice!("stderr acquired twice"))
                } else {
                    Box::new(io::sink())
                },
                terminal_outputs,
            };
            let worker = move || {
                worker_loop(worker_index, &work_rx, &completion_tx, &shutdown_tx, host);
            };
            let builder = thread::Builder::new().name(format!("solveig-io-{worker_index}"));
            if worker_index == PROCESS_WORKER {
                let handle = builder.spawn_scoped(scope, worker).map_err(|error| {
                    RuntimeError::builtin(format!("failed to start IO worker: {error}"))
                })?;
                drop(handle);
            } else {
                let handle = builder.spawn(worker).map_err(|error| {
                    RuntimeError::builtin(format!("failed to start IO worker: {error}"))
                })?;
                drop(handle);
            }
            workers.push(work_tx);
        }
        Ok(Self {
            workers,
            sockets,
            completions,
            completion_tx,
            shutdowns,
            requests: Vec::new(),
            streaming_processes: BTreeMap::new(),
            streaming_http_uploads: BTreeMap::new(),
            free_requests: Vec::new(),
            next_worker: 0,
            handle_workers: BTreeMap::from([
                (HandleId(0), INPUT_WORKER),
                (HandleId(1), STDOUT_WORKER),
                (HandleId(2), STDERR_WORKER),
            ]),
            next_child_process: 0,
            next_handle: FIRST_FILE_HANDLE,
            args: args.to_vec(),
            cwd,
            environment: std::env::vars_os()
                .filter_map(|(name, value)| {
                    let name = name.into_string().ok()?;
                    validate_environment_name(&name).ok()?;
                    Some((name, value.into_string().ok()?))
                })
                .collect(),
            program_name,
        })
    }

    pub(super) fn issue(
        &mut self,
        process: ProcessId,
        request: IoRequest,
    ) -> Result<RequestId, RuntimeError> {
        if self.workers.is_empty() {
            return Err(RuntimeError::builtin(
                "IO request issued without an active worker pool".to_string(),
            ));
        }
        let opening_handle = match &request {
            IoRequest::Handle(HandleRequest::OpenFile { handle, .. })
            | IoRequest::OpenHttp { handle, .. }
            | IoRequest::StartHttpUpload { handle, .. } => Some(*handle),
            _ => None,
        };
        let closing_handle = match &request {
            IoRequest::Handle(HandleRequest::Close(handle))
            | IoRequest::CloseHttpUpload(handle) => Some(*handle),
            _ => None,
        };
        let worker_index = match &request {
            IoRequest::ReadLine => INPUT_WORKER,
            IoRequest::Print(_)
            | IoRequest::Connect { .. }
            | IoRequest::StartTlsClient { .. }
            | IoRequest::Listen { .. }
            | IoRequest::Accept(_)
            | IoRequest::SendBytes { .. }
            | IoRequest::RecvBytes { .. }
            | IoRequest::CloseSocket(_)
            | IoRequest::BindUdp { .. }
            | IoRequest::SendDatagram { .. }
            | IoRequest::RecvDatagram { .. }
            | IoRequest::StartHttpUpload { .. }
            | IoRequest::ContinueHttpUpload { .. }
            | IoRequest::CloseHttpUpload(_) => STDOUT_WORKER,
            IoRequest::Handle(HandleRequest::OpenFile { handle, .. }) => self
                .handle_workers
                .get(handle)
                .copied()
                .expect("ICE: reserved file handle has a worker"),
            IoRequest::Handle(request) => {
                let handle = request.handle();
                if self.streaming_http_upload(handle).is_ok() {
                    0
                } else {
                    self.handle_workers
                        .get(&handle)
                        .copied()
                        .unwrap_or_else(|| stale_handle_worker(handle))
                }
            }
            IoRequest::OpenHttp { handle, .. } => self
                .handle_workers
                .get(handle)
                .copied()
                .expect("ICE: reserved HTTP handle has a worker"),
            IoRequest::ReadFile { .. }
            | IoRequest::ReadFileBytes { .. }
            | IoRequest::WriteFile { .. }
            | IoRequest::WriteFileBytes { .. }
            | IoRequest::Filesystem(_)
            | IoRequest::ReadProcessStdout { .. }
            | IoRequest::ReadProcessStderr { .. }
            | IoRequest::WriteProcessStdin { .. }
            | IoRequest::CloseProcessStdin(_)
            | IoRequest::WaitProcess(_)
            | IoRequest::TerminateProcess(_)
            | IoRequest::CloseProcess(_)
            | IoRequest::SecureRandomBytes(_)
            | IoRequest::ResolveHost(_)
            | IoRequest::Http(_) => GENERAL_WORKER_START + self.next_worker % GENERAL_WORKER_COUNT,
            IoRequest::Process(_) | IoRequest::StartProcess(_) => PROCESS_WORKER,
        };
        let id = if let Some(raw) = self.free_requests.pop() {
            let Some(slot) = self.requests.get_mut(raw as usize) else {
                solveig_base::ice!("free IO request id was outside the request table");
            };
            if slot.owner.replace(RequestOwner::Process(process)).is_some() {
                solveig_base::ice!("free IO request id was still in use");
            }
            if slot.worker.is_some() {
                solveig_base::ice!("free IO request retained a worker association");
            }
            if slot.cancellation.is_some() {
                solveig_base::ice!("free IO request retained process cancellation state");
            }
            if slot.opening_handle.is_some() || slot.closing_handle.is_some() {
                solveig_base::ice!("free IO request retained a handle lifecycle transition");
            }
            if slot.closing_process.is_some() {
                solveig_base::ice!("free IO request retained a closing process");
            }
            if slot.closing_http_upload.is_some() {
                solveig_base::ice!("free IO request retained a closing HTTP upload");
            }
            slot.opening_handle = opening_handle;
            slot.closing_handle = closing_handle;
            RequestId(raw)
        } else {
            let raw = u32::try_from(self.requests.len()).map_err(|_too_many_requests| {
                RuntimeError::builtin("IO request table exhausted".to_string())
            })?;
            self.requests.push(RequestSlot {
                owner: Some(RequestOwner::Process(process)),
                worker: None,
                cancellation: None,
                opening_handle,
                closing_handle,
                closing_process: None,
                closing_http_upload: None,
            });
            RequestId(raw)
        };
        self.next_worker = self.next_worker.wrapping_add(1);

        let issued = match request {
            IoRequest::Connect { host, port } => self
                .sockets
                .issue(id, SocketRequest::Connect { host, port }),
            IoRequest::StartTlsClient {
                socket,
                server_name,
                trust_pem,
            } => self.sockets.issue(
                id,
                SocketRequest::StartTlsClient {
                    socket,
                    server_name,
                    trust_pem,
                },
            ),
            IoRequest::Listen { port } => self.sockets.issue(id, SocketRequest::Listen { port }),
            IoRequest::Accept(socket) => self.sockets.issue(id, SocketRequest::Accept(socket)),
            IoRequest::SendBytes { socket, bytes } => self
                .sockets
                .issue(id, SocketRequest::Send { socket, bytes }),
            IoRequest::RecvBytes { socket, maximum } => self
                .sockets
                .issue(id, SocketRequest::Recv { socket, maximum }),
            IoRequest::CloseSocket(socket) => self.sockets.issue(id, SocketRequest::Close(socket)),
            IoRequest::BindUdp { port } => self.sockets.issue(id, SocketRequest::BindUdp { port }),
            IoRequest::SendDatagram {
                socket,
                host,
                port,
                bytes,
            } => self.sockets.issue(
                id,
                SocketRequest::SendDatagram {
                    socket,
                    host,
                    port,
                    bytes,
                },
            ),
            IoRequest::RecvDatagram { socket, maximum } => self
                .sockets
                .issue(id, SocketRequest::RecvDatagram { socket, maximum }),
            IoRequest::Process(request) => {
                let (signal_tx, signals) = mpsc::channel();
                let Some(slot) = self.requests.get_mut(id.0 as usize) else {
                    solveig_base::ice!("process request had no request-table slot");
                };
                slot.worker = Some(worker_index);
                slot.cancellation = Some(IoCancellation::StrictProcess(signal_tx.clone()));
                let Some(worker) = self.workers.get(worker_index) else {
                    solveig_base::ice!("IO request routing selected an absent worker");
                };
                worker
                    .send(IoWork::Process {
                        id,
                        request,
                        signals,
                        signal_tx,
                    })
                    .map_err(|_disconnected| {
                        RuntimeError::builtin("IO worker pool stopped unexpectedly".to_string())
                    })
            }
            IoRequest::StartProcess(request) => {
                let (signal_tx, signals) = mpsc::channel();
                let Some(slot) = self.requests.get_mut(id.0 as usize) else {
                    solveig_base::ice!("process-start request had no request-table slot");
                };
                slot.worker = Some(worker_index);
                slot.cancellation = Some(IoCancellation::StrictProcess(signal_tx));
                let Some(worker) = self.workers.get(worker_index) else {
                    solveig_base::ice!("IO request routing selected an absent worker");
                };
                worker
                    .send(IoWork::StartProcess {
                        id,
                        request,
                        signals,
                    })
                    .map_err(|_disconnected| {
                        RuntimeError::builtin("IO worker pool stopped unexpectedly".to_string())
                    })
            }
            IoRequest::ReadProcessStdout { process, maximum } => {
                self.issue_streaming_operation(id, process, |resource| {
                    resource.read_stdout(id, maximum)
                })
            }
            IoRequest::ReadProcessStderr { process, maximum } => {
                self.issue_streaming_operation(id, process, |resource| {
                    resource.read_stderr(id, maximum)
                })
            }
            IoRequest::WriteProcessStdin { process, bytes } => {
                self.issue_streaming_operation(id, process, move |resource| {
                    resource.write_stdin(id, bytes)
                })
            }
            IoRequest::CloseProcessStdin(process) => {
                self.issue_streaming_operation(id, process, |resource| resource.close_stdin(id))
            }
            IoRequest::WaitProcess(process) => {
                self.issue_streaming_operation(id, process, |resource| resource.wait(id))
            }
            IoRequest::TerminateProcess(process) => {
                self.issue_streaming_operation(id, process, |resource| resource.terminate(id))
            }
            IoRequest::CloseProcess(process) => self.issue_close_process(id, process),
            IoRequest::StartHttpUpload { handle, request } => {
                self.issue_start_http_upload_resource(id, handle, request)
            }
            IoRequest::ContinueHttpUpload { handle, bytes } => {
                self.issue_continue_http_upload_resource(id, handle, bytes)
            }
            IoRequest::CloseHttpUpload(handle) => self.issue_close_http_upload_resource(id, handle),
            IoRequest::Handle(HandleRequest::GetBytes { handle, maximum })
                if self.streaming_http_upload(handle).is_ok() =>
            {
                self.issue_read_http_upload_resource(id, handle, maximum)
            }
            request => {
                let Some(slot) = self.requests.get_mut(id.0 as usize) else {
                    solveig_base::ice!("worker request had no request-table slot");
                };
                slot.worker = Some(worker_index);
                let Some(worker) = self.workers.get(worker_index) else {
                    solveig_base::ice!("IO request routing selected an absent worker");
                };
                worker
                    .send(IoWork::Request { id, request })
                    .map_err(|_disconnected| {
                        RuntimeError::builtin("IO worker pool stopped unexpectedly".to_string())
                    })
            }
        };

        if let Err(error) = issued {
            let opening_handle = {
                let Some(slot) = self.requests.get_mut(id.0 as usize) else {
                    solveig_base::ice!("failed IO request vanished from the request table");
                };
                slot.owner = None;
                slot.worker = None;
                slot.cancellation = None;
                slot.closing_handle = None;
                if let Some(process) = slot.closing_process.take() {
                    process.shutdown_and_join();
                }
                if let Some(upload) = slot.closing_http_upload.take() {
                    upload.shutdown_and_join();
                }
                slot.opening_handle.take()
            };
            if let Some(handle) = opening_handle {
                self.release_opening_handle(handle);
            }
            self.free_requests.push(id.0);
            return Err(error);
        }
        Ok(id)
    }

    fn issue_streaming_operation(
        &mut self,
        request: RequestId,
        process: ChildProcessId,
        operation: impl FnOnce(&mut StreamingProcess) -> io::Result<()>,
    ) -> Result<(), RuntimeError> {
        operation(self.streaming_process_mut(process)?)
            .map_err(|error| streaming_issue_error(&error))?;
        self.track_streaming_cancellation(request, process);
        Ok(())
    }

    fn issue_close_process(
        &mut self,
        request: RequestId,
        process: ChildProcessId,
    ) -> Result<(), RuntimeError> {
        let Some(resource) = self.streaming_processes.remove(&process) else {
            return Err(unknown_streaming_process(process));
        };
        if let Err(error) = resource.close(request) {
            resource.shutdown_and_join();
            return Err(streaming_issue_error(&error));
        }
        let Some(slot) = self.requests.get_mut(request.0 as usize) else {
            solveig_base::ice!("close-process request had no request-table slot");
        };
        slot.closing_process = Some(resource);
        Ok(())
    }

    fn track_streaming_cancellation(&mut self, request: RequestId, process: ChildProcessId) {
        let Some(slot) = self.requests.get_mut(request.0 as usize) else {
            solveig_base::ice!("streaming-process request had no request-table slot");
        };
        slot.cancellation = Some(IoCancellation::StreamingProcess(process));
    }

    fn track_http_upload_cancellation(&mut self, request: RequestId, handle: HandleId) {
        let Some(slot) = self.requests.get_mut(request.0 as usize) else {
            solveig_base::ice!("HTTP upload request had no request-table slot");
        };
        slot.cancellation = Some(IoCancellation::StreamingHttpUpload(handle));
    }

    fn issue_start_http_upload_resource(
        &mut self,
        request_id: RequestId,
        handle: HandleId,
        request: HttpRequest,
    ) -> Result<(), RuntimeError> {
        let resource =
            streaming_http_upload::start(handle, request, request_id, self.completion_tx.clone())
                .map_err(|error| {
                RuntimeError::builtin(format!("failed to start HTTP upload: {error}"))
            })?;
        if self
            .streaming_http_uploads
            .insert(handle, resource)
            .is_some()
        {
            solveig_base::ice!("new HTTP upload replaced a live handle")
        }
        self.track_http_upload_cancellation(request_id, handle);
        Ok(())
    }

    fn issue_continue_http_upload_resource(
        &mut self,
        request_id: RequestId,
        handle: HandleId,
        bytes: Option<Vec<u8>>,
    ) -> Result<(), RuntimeError> {
        self.streaming_http_upload(handle)?
            .supply(request_id, bytes)
            .map_err(|error| streaming_http_upload_issue_error(&error))?;
        self.track_http_upload_cancellation(request_id, handle);
        Ok(())
    }

    fn issue_read_http_upload_resource(
        &mut self,
        request_id: RequestId,
        handle: HandleId,
        maximum: i64,
    ) -> Result<(), RuntimeError> {
        self.streaming_http_upload(handle)?
            .read(request_id, maximum)
            .map_err(|error| streaming_http_upload_issue_error(&error))?;
        self.track_http_upload_cancellation(request_id, handle);
        Ok(())
    }

    fn streaming_http_upload(
        &self,
        handle: HandleId,
    ) -> Result<&StreamingHttpUpload, RuntimeError> {
        self.streaming_http_uploads.get(&handle).ok_or_else(|| {
            RuntimeError::builtin(format!("unknown HTTP upload Handle identity {}", handle.0))
        })
    }

    fn issue_close_http_upload_resource(
        &mut self,
        request: RequestId,
        handle: HandleId,
    ) -> Result<(), RuntimeError> {
        let Some(resource) = self.streaming_http_uploads.remove(&handle) else {
            return Err(unknown_http_upload(handle));
        };
        if let Err(error) = resource.close(request) {
            resource.shutdown_and_join();
            return Err(streaming_http_upload_issue_error(&error));
        }
        let Some(request_slot) = self.requests.get_mut(request.0 as usize) else {
            solveig_base::ice!("close-upload request had no request-table slot");
        };
        request_slot.closing_http_upload = Some(resource);
        Ok(())
    }

    fn streaming_process_mut(
        &mut self,
        process: ChildProcessId,
    ) -> Result<&mut StreamingProcess, RuntimeError> {
        self.streaming_processes
            .get_mut(&process)
            .ok_or_else(|| unknown_streaming_process(process))
    }

    pub(super) fn register_streaming_process(
        &mut self,
        process: StreamingProcess,
    ) -> Result<u64, RuntimeError> {
        let id = ChildProcessId(self.next_child_process);
        let Some(next_child_process) = self.next_child_process.checked_add(1) else {
            process.shutdown_and_join();
            return Err(RuntimeError::builtin(
                "child-process identity space exhausted".to_string(),
            ));
        };
        self.next_child_process = next_child_process;
        if self.streaming_processes.insert(id, process).is_some() {
            solveig_base::ice!("new child process replaced a live identity")
        }
        Ok(id.0)
    }

    pub(super) fn issue_open_file(
        &mut self,
        process: ProcessId,
        path: PathBuf,
        mode: FileMode,
    ) -> Result<RequestId, RuntimeError> {
        let worker = GENERAL_WORKER_START + self.next_worker % GENERAL_WORKER_COUNT;
        let handle = self.reserve_handle(worker)?;
        self.issue(
            process,
            IoRequest::Handle(HandleRequest::OpenFile { handle, path, mode }),
        )
    }

    pub(super) fn issue_open_http(
        &mut self,
        process: ProcessId,
        request: HttpRequest,
    ) -> Result<RequestId, RuntimeError> {
        let worker = GENERAL_WORKER_START + self.next_worker % GENERAL_WORKER_COUNT;
        let handle = self.reserve_handle(worker)?;
        self.issue(process, IoRequest::OpenHttp { handle, request })
    }

    pub(super) fn issue_start_http_upload(
        &mut self,
        process: ProcessId,
        request: HttpRequest,
    ) -> Result<RequestId, RuntimeError> {
        let handle = self.reserve_http_upload_handle()?;
        self.issue(process, IoRequest::StartHttpUpload { handle, request })
    }

    pub(super) fn issue_continue_http_upload(
        &mut self,
        process: ProcessId,
        handle: HandleId,
        bytes: Option<Vec<u8>>,
    ) -> Result<RequestId, RuntimeError> {
        self.issue(process, IoRequest::ContinueHttpUpload { handle, bytes })
    }

    pub(super) fn issue_close_http_upload(
        &mut self,
        process: ProcessId,
        handle: HandleId,
    ) -> Result<RequestId, RuntimeError> {
        self.issue(process, IoRequest::CloseHttpUpload(handle))
    }

    fn reserve_handle(&mut self, worker: usize) -> Result<HandleId, RuntimeError> {
        let handle = self.next_handle()?;
        if self.handle_workers.insert(handle, worker).is_some() {
            solveig_base::ice!("new handle replaced a live worker route")
        }
        Ok(handle)
    }

    fn reserve_http_upload_handle(&mut self) -> Result<HandleId, RuntimeError> {
        self.next_handle()
    }

    fn next_handle(&mut self) -> Result<HandleId, RuntimeError> {
        let handle = HandleId(self.next_handle);
        self.next_handle = self
            .next_handle
            .checked_add(1)
            .ok_or_else(|| RuntimeError::builtin("handle identity space exhausted".to_string()))?;
        Ok(handle)
    }

    pub(super) fn try_completion(
        &mut self,
    ) -> Result<Option<(RequestId, ProcessId, IoResult)>, RuntimeError> {
        loop {
            match self.completions.try_recv() {
                Ok(completion) => {
                    if let Some(completion) = self.finish_completion(completion)? {
                        return Ok(Some(completion));
                    }
                }
                Err(mpsc::TryRecvError::Empty) => return Ok(None),
                Err(mpsc::TryRecvError::Disconnected) if !self.has_wakeable_request() => {
                    return Ok(None);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    return Err(RuntimeError::builtin(
                        "IO completion queue stopped with pending requests".to_string(),
                    ));
                }
            }
        }
    }

    pub(super) fn wait_completion(
        &mut self,
    ) -> Result<Option<(RequestId, ProcessId, IoResult)>, RuntimeError> {
        let completion = self.completions.recv().map_err(|_disconnected| {
            RuntimeError::builtin("IO completion queue stopped with pending requests".to_string())
        })?;
        self.finish_completion(completion)
    }

    pub(super) fn wait_completion_timeout(
        &mut self,
        timeout: Duration,
    ) -> Result<Option<(RequestId, ProcessId, IoResult)>, RuntimeError> {
        match self.completions.recv_timeout(timeout) {
            Ok(completion) => self.finish_completion(completion),
            Err(mpsc::RecvTimeoutError::Timeout) => Ok(None),
            Err(mpsc::RecvTimeoutError::Disconnected) if !self.has_wakeable_request() => Ok(None),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(RuntimeError::builtin(
                "IO completion queue stopped with pending requests".to_string(),
            )),
        }
    }

    pub(super) fn cancel(&mut self, id: RequestId, process: ProcessId) -> Result<(), RuntimeError> {
        let Some(slot) = self.requests.get_mut(id.0 as usize) else {
            solveig_base::ice!("cancelled IO request was outside the request table");
        };
        let cancellation = match slot.owner {
            Some(RequestOwner::Process(owner)) if owner == process => {
                slot.owner = Some(RequestOwner::Cancelled);
                if let Some(process) = slot.closing_process.as_ref() {
                    process.cancel();
                }
                if let Some(upload) = slot.closing_http_upload.as_ref() {
                    upload.cancel(id);
                }
                slot.cancellation.take()
            }
            Some(RequestOwner::Process(_)) | Some(RequestOwner::Cancelled) | None => {
                solveig_base::ice!("cancelled IO request did not belong to the blocked process")
            }
        };
        if let Some(cancellation) = cancellation {
            match cancellation {
                IoCancellation::StrictProcess(cancellation) => {
                    drop(cancellation.send(ProcessSignal::Cancel));
                }
                IoCancellation::StreamingProcess(process) => {
                    if let Some(process) = self.streaming_processes.get(&process) {
                        process.cancel();
                    }
                }
                IoCancellation::StreamingHttpUpload(handle) => {
                    if let Ok(upload) = self.streaming_http_upload(handle) {
                        upload.cancel(id);
                    }
                }
            }
        }
        self.sockets.cancel(id)?;
        Ok(())
    }

    pub(super) fn has_wakeable_request(&self) -> bool {
        self.requests
            .iter()
            .any(|request| matches!(request.owner, Some(RequestOwner::Process(_))))
    }

    #[cfg(test)]
    pub(super) fn has_live_streaming_processes(&self) -> bool {
        !self.streaming_processes.is_empty()
    }

    pub(super) fn report_thread_failure(
        &self,
        thread_id: u64,
        error: &RuntimeError,
    ) -> Result<(), RuntimeError> {
        let Some(worker) = self.workers.get(STDERR_WORKER) else {
            return Err(RuntimeError::builtin(
                "thread failure reported without an active stderr worker".to_string(),
            ));
        };
        worker
            .send(IoWork::ReportError(format!(
                "thread {thread_id} failed: {error}\n"
            )))
            .map_err(|_disconnected| {
                RuntimeError::builtin("stderr worker stopped unexpectedly".to_string())
            })
    }

    pub(super) fn args(&self) -> &[String] {
        &self.args
    }

    pub(super) fn get_env(&self, name: &str) -> Result<Option<&str>, IoFailure> {
        validate_environment_name(name).map_err(IoFailure::GetEnv)?;
        Ok(self.environment.get(name).map(String::as_str))
    }

    pub(super) fn set_env(&mut self, name: String, value: String) -> Result<(), IoFailure> {
        validate_environment_name(&name).map_err(IoFailure::SetEnv)?;
        if value.contains('\0') {
            return Err(IoFailure::SetEnv(
                "environment values cannot contain NUL".to_string(),
            ));
        }
        self.environment.insert(name, value);
        Ok(())
    }

    pub(super) fn environment(&self) -> &std::collections::BTreeMap<String, String> {
        &self.environment
    }

    pub(super) fn program_name(&self) -> &str {
        &self.program_name
    }

    pub(super) fn current_directory(&self) -> &Path {
        &self.cwd
    }

    pub(super) fn set_current_directory(&mut self, path: PathBuf) {
        self.cwd = path;
    }

    pub(super) fn resolve_path(&self, path: &str) -> PathBuf {
        let path = Path::new(path);
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.cwd.join(path)
        }
    }

    fn finish_completion(
        &mut self,
        completion: IoCompletion,
    ) -> Result<Option<(RequestId, ProcessId, IoResult)>, RuntimeError> {
        let (owner, opening_handle, closing_handle, closing_process, closing_http_upload) = {
            let Some(slot) = self.requests.get_mut(completion.id.0 as usize) else {
                solveig_base::ice!("IO completion referenced an unknown request");
            };
            let Some(owner) = slot.owner.take() else {
                solveig_base::ice!("IO request completed more than once");
            };
            slot.worker = None;
            slot.cancellation = None;
            (
                owner,
                slot.opening_handle.take(),
                slot.closing_handle.take(),
                slot.closing_process.take(),
                slot.closing_http_upload.take(),
            )
        };
        if let Some(process) = closing_process {
            process.join()?;
        }
        if let Some(upload) = closing_http_upload {
            upload.join()?;
        }
        if let Some(handle) = closing_handle {
            self.handle_workers.remove(&handle);
        }
        if let Some(handle) = opening_handle {
            match (&owner, &completion.result) {
                (RequestOwner::Cancelled, _) => self.cleanup_unclaimed_handle(handle)?,
                (RequestOwner::Process(_), IoResult::Failed(_)) => {
                    self.release_opening_handle(handle);
                }
                (RequestOwner::Process(_), _) => {}
            }
        }
        self.free_requests.push(completion.id.0);
        Ok(match (owner, completion.result) {
            (RequestOwner::Process(process), result) => Some((completion.id, process, result)),
            (RequestOwner::Cancelled, IoResult::StreamingProcess(process)) => {
                process.shutdown_and_join();
                None
            }
            (RequestOwner::Cancelled, _result) => None,
        })
    }

    fn release_opening_handle(&mut self, handle: HandleId) {
        self.handle_workers.remove(&handle);
        if let Some(upload) = self.streaming_http_uploads.remove(&handle) {
            upload.shutdown_and_join();
        }
    }

    fn cleanup_unclaimed_handle(&mut self, handle: HandleId) -> Result<(), RuntimeError> {
        if let Some(upload) = self.streaming_http_uploads.remove(&handle) {
            upload.shutdown_and_join();
        }
        let Some(worker_index) = self.handle_workers.remove(&handle) else {
            return Ok(());
        };
        let Some(worker) = self.workers.get(worker_index) else {
            solveig_base::ice!("unclaimed handle had an absent worker")
        };
        worker
            .send(IoWork::CloseHandle(handle))
            .map_err(|_disconnected| {
                RuntimeError::builtin(
                    "IO worker stopped before cancelled handle cleanup".to_string(),
                )
            })
    }
}

impl Drop for IoSubsystem {
    fn drop(&mut self) {
        let abandoned_workers = self
            .requests
            .iter()
            .filter(|slot| slot.owner.is_some())
            .filter_map(|slot| slot.worker)
            .filter(|worker| *worker < DETACHED_WORKER_COUNT)
            .collect::<HashSet<_>>();
        for slot in &mut self.requests {
            if let Some(IoCancellation::StrictProcess(cancellation)) = slot.cancellation.take() {
                drop(cancellation.send(ProcessSignal::Cancel));
            }
            if let Some(process) = slot.closing_process.take() {
                process.shutdown_and_join();
            }
            if let Some(upload) = slot.closing_http_upload.take() {
                upload.shutdown_and_join();
            }
        }
        for (_, process) in std::mem::take(&mut self.streaming_processes) {
            process.shutdown_and_join();
        }
        for (_, upload) in std::mem::take(&mut self.streaming_http_uploads) {
            upload.shutdown_and_join();
        }

        for worker in &self.workers {
            drop(worker.send(IoWork::Shutdown));
        }

        let mut stopping = (0..DETACHED_WORKER_COUNT)
            .filter(|worker| !abandoned_workers.contains(worker))
            .collect::<HashSet<_>>();
        let deadline = Instant::now() + WORKER_SHUTDOWN_GRACE;
        while !stopping.is_empty() {
            let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
                break;
            };
            match self.shutdowns.recv_timeout(remaining) {
                Ok(worker) => {
                    stopping.remove(&worker);
                }
                Err(mpsc::RecvTimeoutError::Timeout | mpsc::RecvTimeoutError::Disconnected) => {
                    break;
                }
            }
        }
    }
}

fn unknown_streaming_process(process: ChildProcessId) -> RuntimeError {
    RuntimeError::builtin(format!("unknown ChildProcess identity {}", process.0))
}

fn streaming_issue_error(error: &io::Error) -> RuntimeError {
    RuntimeError::builtin(format!("failed to issue child-process IO: {error}"))
}

fn unknown_http_upload(handle: HandleId) -> RuntimeError {
    RuntimeError::builtin(format!("unknown HTTP upload Handle identity {}", handle.0))
}

fn streaming_http_upload_issue_error(error: &io::Error) -> RuntimeError {
    RuntimeError::builtin(format!("failed to issue HTTP upload IO: {error}"))
}

fn stale_handle_worker(handle: HandleId) -> usize {
    match handle {
        crate::handle::STDIN_HANDLE => INPUT_WORKER,
        crate::handle::STDOUT_HANDLE => STDOUT_WORKER,
        crate::handle::STDERR_HANDLE => STDERR_WORKER,
        _ => {
            let offset = usize::try_from(handle.0 % GENERAL_WORKER_COUNT as u64)
                .unwrap_or_else(|_| solveig_base::ice!("general worker offset did not fit usize"));
            GENERAL_WORKER_START + offset
        }
    }
}

fn validate_environment_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        Err("environment variable names cannot be empty".to_string())
    } else if name.contains(['=', '\0']) {
        Err("environment variable names cannot contain '=' or NUL".to_string())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opening_slot(owner: RequestOwner, handle: HandleId) -> RequestSlot {
        RequestSlot {
            owner: Some(owner),
            worker: None,
            cancellation: None,
            opening_handle: Some(handle),
            closing_handle: None,
            closing_process: None,
            closing_http_upload: None,
        }
    }

    #[test]
    fn released_handle_routes_do_not_accumulate_or_alias() {
        let mut io = IoSubsystem::inactive();
        let first = io
            .reserve_handle(GENERAL_WORKER_START)
            .expect("first handle");
        io.release_opening_handle(first);

        for _ in 0..10_000 {
            let handle = io
                .reserve_handle(GENERAL_WORKER_START)
                .expect("handle identity should remain available");
            assert_ne!(handle, first);
            io.release_opening_handle(handle);
        }

        assert!(io.handle_workers.is_empty());
        assert!(io.streaming_http_uploads.is_empty());
        assert_eq!(io.next_handle, FIRST_FILE_HANDLE + 10_001);
    }

    #[test]
    fn cancelled_acquisition_closes_the_unclaimed_worker_handle() {
        let mut io = IoSubsystem::inactive();
        let (worker_tx, worker_rx) = mpsc::channel();
        io.workers.push(worker_tx);
        let handle = io.reserve_handle(0).expect("reserved handle");
        io.requests
            .push(opening_slot(RequestOwner::Cancelled, handle));

        let completion = IoCompletion {
            id: RequestId(0),
            result: IoResult::Handle(handle),
        };
        assert!(
            io.finish_completion(completion)
                .expect("cancelled completion should clean up")
                .is_none()
        );
        assert!(!io.handle_workers.contains_key(&handle));
        assert!(matches!(
            worker_rx.try_recv(),
            Ok(IoWork::CloseHandle(closed)) if closed == handle
        ));
    }

    #[test]
    fn failed_acquisition_releases_its_route_without_worker_cleanup() {
        let mut io = IoSubsystem::inactive();
        let handle = io
            .reserve_handle(GENERAL_WORKER_START)
            .expect("reserved handle");
        let owner = ProcessId::from_u64(7);
        io.requests
            .push(opening_slot(RequestOwner::Process(owner), handle));

        let completion = IoCompletion {
            id: RequestId(0),
            result: IoResult::Failed(IoFailure::Handle(HandleFailure::Open {
                path: PathBuf::from("missing"),
                source: io::Error::new(io::ErrorKind::NotFound, "missing"),
            })),
        };
        let Some((_request, completed_owner, IoResult::Failed(_))) = io
            .finish_completion(completion)
            .expect("failed completion should remain deliverable")
        else {
            panic!("failed acquisition returned an unexpected completion")
        };
        assert_eq!(completed_owner, owner);
        assert!(!io.handle_workers.contains_key(&handle));
    }
}
