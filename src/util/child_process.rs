//! Running external commands without hanging the app (#208, #209, #210).
//!
//! Shared by the code-block runner and the Live Pipeline panel:
//! - [`spawn_readers`] drains each output pipe on its own thread for as long as
//!   the pipe is open, so a chatty command never blocks on a full pipe, and
//!   [`OutputReaders::finish`] stops waiting after a grace period, so a
//!   descendant that keeps the pipes open cannot hold a run in "running".
//! - [`CappedBuffer`] keeps at most a fixed number of bytes and records whether
//!   anything was dropped.
//! - [`ProcessTree`] puts the command and everything it starts in one group
//!   (Unix process group / Windows Job Object), so Stop and timeouts end them all.

use std::io::{self, ErrorKind, Read};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// How long to keep collecting output after the command exited or was killed.
///
/// Readers normally finish at once (the pipes close with the process). Only a
/// descendant that inherited the pipes and is still running keeps them open.
pub const OUTPUT_DRAIN_GRACE: Duration = Duration::from_millis(1000);

/// How long [`ProcessTree::kill`] waits for the killed child to be reaped.
pub const KILL_WAIT: Duration = Duration::from_millis(2000);

/// Output kept in memory, capped at a fixed size.
#[derive(Debug, Clone, Default)]
pub struct CappedBuffer {
    bytes: Vec<u8>,
    cap: usize,
    truncated: bool,
}

impl CappedBuffer {
    pub fn new(cap: usize) -> Self {
        Self {
            bytes: Vec::new(),
            cap,
            truncated: false,
        }
    }

    /// Append `chunk`, keeping at most `cap` bytes in total.
    pub fn push(&mut self, chunk: &[u8]) {
        let room = self.cap.saturating_sub(self.bytes.len());
        if chunk.len() > room {
            self.truncated = true;
        }
        self.bytes
            .extend_from_slice(&chunk[..chunk.len().min(room)]);
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// True when some output was dropped because the cap was reached.
    pub fn truncated(&self) -> bool {
        self.truncated
    }
}

/// A pipe plus the callback that receives its bytes.
pub type PipeSink = (Box<dyn Read + Send>, Box<dyn FnMut(&[u8]) + Send>);

/// Reader threads started by [`spawn_readers`].
pub struct OutputReaders {
    done_rx: Receiver<()>,
    pending: usize,
    accept: Arc<AtomicBool>,
}

/// Drain every pipe on its own thread, handing each chunk to its sink.
///
/// Threads read until the pipe closes, even after [`OutputReaders::finish`] has
/// stopped delivering chunks, so a writer never blocks on a full pipe.
pub fn spawn_readers(pipes: Vec<PipeSink>) -> OutputReaders {
    let (done_tx, done_rx) = mpsc::channel();
    let accept = Arc::new(AtomicBool::new(true));
    let pending = pipes.len();
    for (mut pipe, mut sink) in pipes {
        let done_tx = done_tx.clone();
        let accept = Arc::clone(&accept);
        thread::spawn(move || {
            let mut buf = [0u8; 8192];
            let mut retries = 0u32;
            loop {
                match pipe.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        retries = 0;
                        if accept.load(Ordering::Acquire) {
                            sink(&buf[..n]);
                        }
                    }
                    // A signal or a momentarily empty non-blocking pipe: keep
                    // draining, or the writer could block on a full pipe.
                    Err(e) if is_transient_read_error(&e) && retries < MAX_READ_RETRIES => {
                        retries += 1;
                        if e.kind() == ErrorKind::WouldBlock {
                            thread::sleep(Duration::from_millis(5));
                        }
                    }
                    // Anything else means the pipe is unusable; a closed pipe
                    // (the writer exited) already reads as `Ok(0)`.
                    Err(_) => break,
                }
            }
            let _ = done_tx.send(());
        });
    }
    OutputReaders {
        done_rx,
        pending,
        accept,
    }
}

/// Consecutive transient read errors tolerated before a reader gives up.
const MAX_READ_RETRIES: u32 = 1000;

fn is_transient_read_error(e: &io::Error) -> bool {
    matches!(e.kind(), ErrorKind::Interrupted | ErrorKind::WouldBlock)
}

impl OutputReaders {
    /// Wait up to `grace` for every pipe to close, then stop delivering output.
    ///
    /// Returns `true` when all readers finished in time. Readers still running
    /// (pipes held by a surviving descendant) are left to drain in the background.
    pub fn finish(mut self, grace: Duration) -> bool {
        let deadline = Instant::now() + grace;
        while self.pending > 0 {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.done_rx.recv_timeout(left) {
                Ok(()) => self.pending -= 1,
                Err(_) => break,
            }
        }
        self.accept.store(false, Ordering::Release);
        self.pending == 0
    }
}

/// The command and every process it starts, so they can be ended together.
pub struct ProcessTree {
    #[cfg(windows)]
    job: Option<JobHandle>,
}

/// Windows creation flag that keeps the child's first thread from running.
#[cfg(windows)]
const CREATE_SUSPENDED: u32 = 0x0000_0004;

impl ProcessTree {
    /// Spawn `cmd` so that it and every process it starts can be killed together.
    ///
    /// `windows_creation_flags` replaces [`CommandExt::creation_flags`] on Windows
    /// (e.g. `CREATE_NO_WINDOW`), which must not be set on `cmd` separately: the
    /// child is created suspended, assigned to a Job Object and only then
    /// resumed, so it cannot start a process outside the job. On Unix the child
    /// leads a new process group, and the flags are ignored.
    ///
    /// If the job cannot be set up the child still runs, and
    /// [`Self::tracks_descendants`] is false; [`Self::kill`] then ends the tree by
    /// parent process id instead. If the child cannot be resumed it is killed and
    /// the error returned.
    ///
    /// [`CommandExt::creation_flags`]: std::os::windows::process::CommandExt::creation_flags
    pub fn spawn(cmd: &mut Command, windows_creation_flags: u32) -> io::Result<(Child, Self)> {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            let _ = windows_creation_flags;
            // New process group whose id is the child's pid, set before exec.
            cmd.process_group(0);
            let child = cmd.spawn()?;
            Ok((child, Self {}))
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(windows_creation_flags | CREATE_SUSPENDED);
            let mut child = cmd.spawn()?;
            let job = match JobHandle::for_child(&child) {
                Ok(job) => Some(job),
                Err(e) => {
                    log::warn!(
                        "Process {} is not in a job object ({e}); Stop ends its tree by parent id",
                        child.id()
                    );
                    None
                }
            };
            if let Err(e) = resume_process(child.id()) {
                let _ = child.kill();
                let _ = wait_bounded(&mut child, KILL_WAIT);
                return Err(io::Error::new(
                    e.kind(),
                    format!("cannot start the process: {e}"),
                ));
            }
            Ok((child, Self { job }))
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = windows_creation_flags;
            Ok((cmd.spawn()?, Self {}))
        }
    }

    /// Whether every process the child starts is known to be in this tree.
    ///
    /// Always true on Unix (process group set before exec). On Windows, false
    /// when the Job Object could not be created or assigned (logged at spawn).
    #[cfg(test)]
    pub fn tracks_descendants(&self) -> bool {
        #[cfg(windows)]
        {
            self.job.is_some()
        }
        #[cfg(not(windows))]
        {
            true
        }
    }

    /// Kill the child and every process it started, then reap the child.
    ///
    /// Waits at most [`KILL_WAIT`] for the child to exit and returns whether it
    /// did, so a process that does not die cannot stall Stop or a timeout.
    pub fn kill(&self, child: &mut Child) -> bool {
        #[cfg(unix)]
        {
            // `process_group(0)` made the child the leader of group `pid`.
            if let Ok(pgid) = libc::pid_t::try_from(child.id()) {
                // SAFETY: plain syscall; a negative pid addresses the process group.
                unsafe {
                    libc::kill(-pgid, libc::SIGKILL);
                }
            }
        }
        #[cfg(windows)]
        match &self.job {
            Some(job) => job.terminate(),
            None => kill_tree_by_parent_id(child.id()),
        }
        let _ = child.kill();
        let reaped = wait_bounded(child, KILL_WAIT);
        if !reaped {
            log::warn!(
                "Process {} did not exit within {:?} of being killed",
                child.id(),
                KILL_WAIT
            );
        }
        reaped
    }
}

/// Poll `child` until it exits or `limit` passes; true when it exited.
fn wait_bounded(child: &mut Child, limit: Duration) -> bool {
    let deadline = Instant::now() + limit;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return true,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
            Ok(None) | Err(_) => return false,
        }
    }
}

/// Without a job: end `pid` and its descendants with `taskkill /T`, which walks
/// the parent process ids. Bounded, like the rest of [`ProcessTree::kill`].
#[cfg(windows)]
fn kill_tree_by_parent_id(pid: u32) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let spawned = Command::new("taskkill")
        .args(["/T", "/F", "/PID", &pid.to_string()])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
    if let Ok(mut taskkill) = spawned {
        if !wait_bounded(&mut taskkill, KILL_WAIT) {
            let _ = taskkill.kill();
            let _ = wait_bounded(&mut taskkill, KILL_WAIT);
        }
    }
}

/// Resume the threads of a process created with `CREATE_SUSPENDED`.
///
/// `std` closes the primary thread handle after spawning, so the threads are
/// found with a Toolhelp snapshot. A suspended new process has only its
/// primary thread.
#[cfg(windows)]
fn resume_process(pid: u32) -> io::Result<()> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32,
    };
    use windows::Win32::System::Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};

    // SAFETY: a snapshot handle owned here and closed below.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) }.map_err(win_err)?;
    let mut entry = THREADENTRY32 {
        dwSize: std::mem::size_of::<THREADENTRY32>() as u32,
        ..Default::default()
    };
    let mut resumed = 0usize;
    let mut failure: Option<io::Error> = None;
    // SAFETY: `entry` is a valid THREADENTRY32 with `dwSize` set; the snapshot
    // handle is valid until closed.
    let mut more = unsafe { Thread32First(snapshot, &mut entry) }.is_ok();
    while more {
        if entry.th32OwnerProcessID == pid {
            // SAFETY: opening a thread of our own child; closed right after use.
            match unsafe { OpenThread(THREAD_SUSPEND_RESUME, false, entry.th32ThreadID) } {
                Ok(thread) => {
                    // SAFETY: `thread` was opened with THREAD_SUSPEND_RESUME.
                    let previous = unsafe { ResumeThread(thread) };
                    // SAFETY: closing the handle opened above.
                    unsafe {
                        let _ = CloseHandle(thread);
                    }
                    if previous == u32::MAX {
                        failure = Some(io::Error::last_os_error());
                    } else {
                        resumed += 1;
                    }
                }
                Err(e) => failure = Some(win_err(e)),
            }
        }
        // SAFETY: as for `Thread32First`.
        more = unsafe { Thread32Next(snapshot, &mut entry) }.is_ok();
    }
    // SAFETY: closing the snapshot handle created above.
    unsafe {
        let _ = CloseHandle(snapshot);
    }
    match (resumed, failure) {
        (0, Some(e)) => Err(e),
        (0, None) => Err(io::Error::other(format!(
            "no thread found for process {pid}"
        ))),
        _ => Ok(()),
    }
}

/// A `windows` crate error as an `io::Error` carrying the Win32 code.
#[cfg(windows)]
fn win_err(e: windows::core::Error) -> io::Error {
    let hr = e.code().0 as u32;
    if hr & 0xFFFF_0000 == 0x8007_0000 {
        io::Error::from_raw_os_error((hr & 0xFFFF) as i32)
    } else {
        io::Error::other(e)
    }
}

/// A Windows Job Object holding a child and the processes it starts.
#[cfg(windows)]
struct JobHandle(isize);

#[cfg(windows)]
impl JobHandle {
    /// Put a child that has not started running yet into a new job.
    fn for_child(child: &Child) -> io::Result<Self> {
        use std::os::windows::io::AsRawHandle;
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::{CloseHandle, HANDLE};
        use windows::Win32::System::JobObjects::{AssignProcessToJobObject, CreateJobObjectW};

        // SAFETY: an unnamed job with default security; the handle is owned here
        // and closed in `Drop` (or below on failure).
        let job = unsafe { CreateJobObjectW(None, PCWSTR::null()) }.map_err(win_err)?;
        let process = HANDLE(child.as_raw_handle());
        // SAFETY: both handles are valid; `process` is borrowed from `child`.
        if let Err(e) = unsafe { AssignProcessToJobObject(job, process) } {
            // SAFETY: `job` was created above and is not used afterwards.
            unsafe {
                let _ = CloseHandle(job);
            }
            return Err(win_err(e));
        }
        Ok(Self(job.0 as isize))
    }

    fn terminate(&self) {
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::System::JobObjects::TerminateJobObject;
        // SAFETY: the handle stays valid until `Drop`.
        unsafe {
            let _ = TerminateJobObject(HANDLE(self.0 as *mut _), 1);
        }
    }
}

#[cfg(windows)]
impl Drop for JobHandle {
    fn drop(&mut self) {
        use windows::Win32::Foundation::{CloseHandle, HANDLE};
        // SAFETY: closing our own handle once. Without KILL_ON_JOB_CLOSE this
        // does not end processes still in the job (a normal exit leaves them be).
        unsafe {
            let _ = CloseHandle(HANDLE(self.0 as *mut _));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Stdio;
    use std::sync::Mutex;

    #[test]
    fn capped_buffer_keeps_prefix_and_flags_truncation() {
        let mut buf = CappedBuffer::new(5);
        buf.push(b"abc");
        assert!(!buf.truncated());
        buf.push(b"defg");
        assert_eq!(buf.bytes(), b"abcde");
        assert!(buf.truncated());
        buf.push(b"h");
        assert_eq!(buf.bytes(), b"abcde");
    }

    #[test]
    fn readers_collect_all_output_beyond_one_pipe_buffer() {
        // More than a pipe holds (64 KiB on Windows/Linux): must not block or lose data.
        let (mut cmd, expected) = big_output_command(300_000);
        cmd.stdout(Stdio::piped());
        let (mut child, tree) = ProcessTree::spawn(&mut cmd, 0).expect("spawn");
        assert!(tree.tracks_descendants());
        let out = Arc::new(Mutex::new(Vec::new()));
        let sink_out = Arc::clone(&out);
        let readers = spawn_readers(vec![(
            Box::new(child.stdout.take().unwrap()),
            Box::new(move |b: &[u8]| sink_out.lock().unwrap().extend_from_slice(b)),
        )]);
        child.wait().unwrap();
        assert!(readers.finish(Duration::from_secs(10)));
        assert!(out.lock().unwrap().len() >= expected);
    }

    #[test]
    fn finish_returns_after_grace_when_pipe_stays_open() {
        // A writer that keeps the pipe open (like a surviving descendant).
        let (reader, _writer) = std::io::pipe().expect("pipe");
        let readers = spawn_readers(vec![(Box::new(reader), Box::new(|_: &[u8]| {}))]);
        let start = Instant::now();
        assert!(!readers.finish(Duration::from_millis(200)));
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn kill_ends_child_and_grandchild_holding_the_pipe() {
        // The #210 shape: the child starts a long-lived grandchild that inherits stdout.
        let mut cmd = sleeping_tree_command();
        cmd.stdout(Stdio::piped());
        let (mut child, tree) = ProcessTree::spawn(&mut cmd, 0).expect("spawn");
        assert!(tree.tracks_descendants());
        let readers = spawn_readers(vec![(
            Box::new(child.stdout.take().unwrap()),
            Box::new(|_: &[u8]| {}),
        )]);
        thread::sleep(Duration::from_millis(500));

        let start = Instant::now();
        assert!(tree.kill(&mut child), "child reaped");
        // With the whole tree gone, the pipe closes and the reader finishes.
        assert!(readers.finish(Duration::from_secs(10)));
        assert!(start.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn grandchild_started_at_once_is_killed_with_the_tree() {
        // The grandchild is started as the very first thing the child does: it
        // must still be in the tree (the child only runs once it is tracked).
        let mut cmd = immediate_grandchild_command();
        cmd.stdout(Stdio::piped());
        let (mut child, tree) = ProcessTree::spawn(&mut cmd, 0).expect("spawn");
        let readers = spawn_readers(vec![(
            Box::new(child.stdout.take().unwrap()),
            Box::new(|_: &[u8]| {}),
        )]);
        thread::sleep(Duration::from_millis(300));

        assert!(tree.kill(&mut child));
        assert!(
            readers.finish(Duration::from_secs(10)),
            "grandchild ended too"
        );
    }

    #[cfg(windows)]
    #[test]
    fn kill_without_a_job_still_ends_the_tree() {
        // A failed job assign: `kill` falls back to `taskkill /T` by parent id.
        let mut cmd = sleeping_tree_command();
        cmd.stdout(Stdio::piped());
        let (mut child, tree) = ProcessTree::spawn(&mut cmd, 0).expect("spawn");
        drop(tree);
        let untracked = ProcessTree { job: None };
        assert!(!untracked.tracks_descendants());
        let readers = spawn_readers(vec![(
            Box::new(child.stdout.take().unwrap()),
            Box::new(|_: &[u8]| {}),
        )]);
        thread::sleep(Duration::from_millis(500));

        assert!(untracked.kill(&mut child));
        assert!(
            readers.finish(Duration::from_secs(10)),
            "grandchild ended too"
        );
    }

    #[test]
    fn wait_bounded_returns_while_the_child_still_runs() {
        let mut cmd = sleeping_tree_command();
        let (mut child, tree) = ProcessTree::spawn(&mut cmd, 0).expect("spawn");
        let start = Instant::now();
        assert!(!wait_bounded(&mut child, Duration::from_millis(100)));
        assert!(start.elapsed() < Duration::from_secs(5));
        assert!(tree.kill(&mut child));
    }

    /// Yields `Interrupted` and `WouldBlock` between chunks, then EOF.
    struct FlakyPipe(Vec<io::Result<Vec<u8>>>);

    impl Read for FlakyPipe {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.0.is_empty() {
                return Ok(0);
            }
            match self.0.remove(0) {
                Ok(bytes) => {
                    buf[..bytes.len()].copy_from_slice(&bytes);
                    Ok(bytes.len())
                }
                Err(e) => Err(e),
            }
        }
    }

    #[test]
    fn readers_keep_draining_after_transient_errors() {
        let pipe = FlakyPipe(vec![
            Ok(b"ab".to_vec()),
            Err(io::Error::from(ErrorKind::Interrupted)),
            Ok(b"cd".to_vec()),
            Err(io::Error::from(ErrorKind::WouldBlock)),
            Ok(b"ef".to_vec()),
        ]);
        let out = Arc::new(Mutex::new(Vec::new()));
        let sink_out = Arc::clone(&out);
        let readers = spawn_readers(vec![(
            Box::new(pipe),
            Box::new(move |b: &[u8]| sink_out.lock().unwrap().extend_from_slice(b)),
        )]);
        assert!(readers.finish(Duration::from_secs(5)));
        assert_eq!(out.lock().unwrap().as_slice(), b"abcdef");
    }

    #[cfg(windows)]
    fn immediate_grandchild_command() -> Command {
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", "ping -n 30 127.0.0.1"]);
        cmd
    }

    #[cfg(unix)]
    fn immediate_grandchild_command() -> Command {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "sleep 30; true"]);
        cmd
    }

    #[cfg(windows)]
    fn big_output_command(bytes: usize) -> (Command, usize) {
        let mut cmd = Command::new("powershell");
        cmd.args([
            "-NoProfile",
            "-Command",
            &format!("[Console]::Out.Write('x' * {bytes})"),
        ]);
        (cmd, bytes)
    }

    #[cfg(unix)]
    fn big_output_command(bytes: usize) -> (Command, usize) {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", &format!("head -c {bytes} /dev/zero")]);
        (cmd, bytes)
    }

    #[cfg(windows)]
    fn sleeping_tree_command() -> Command {
        // cmd starts a second cmd that waits ~30 s while holding the inherited stdout.
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", "cmd /C ping -n 30 127.0.0.1 & ping -n 30 127.0.0.1"]);
        cmd
    }

    #[cfg(unix)]
    fn sleeping_tree_command() -> Command {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "sleep 30 & sleep 30"]);
        cmd
    }
}
