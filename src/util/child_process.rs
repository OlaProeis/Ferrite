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

use std::io::Read;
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
            loop {
                match pipe.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if accept.load(Ordering::Acquire) {
                            sink(&buf[..n]);
                        }
                    }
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

impl ProcessTree {
    /// Prepare `cmd` so its process tree can be killed as a whole. Call before spawn.
    pub fn configure(cmd: &mut Command) {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            // New process group whose id is the child's pid.
            cmd.process_group(0);
        }
        #[cfg(not(unix))]
        let _ = cmd;
    }

    /// Track the tree of a child spawned from a [`Self::configure`]d command.
    pub fn attach(child: &Child) -> Self {
        #[cfg(windows)]
        {
            Self {
                job: JobHandle::for_child(child),
            }
        }
        #[cfg(not(windows))]
        {
            let _ = child;
            Self {}
        }
    }

    /// Kill the child and every process it started, then reap the child.
    pub fn kill(&self, child: &mut Child) {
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
        if let Some(job) = &self.job {
            job.terminate();
        }
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// A Windows Job Object holding a child and the processes it starts.
#[cfg(windows)]
struct JobHandle(isize);

#[cfg(windows)]
impl JobHandle {
    fn for_child(child: &Child) -> Option<Self> {
        use std::os::windows::io::AsRawHandle;
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::{CloseHandle, HANDLE};
        use windows::Win32::System::JobObjects::{AssignProcessToJobObject, CreateJobObjectW};

        // SAFETY: an unnamed job with default security; the handle is owned here
        // and closed in `Drop` (or below on failure).
        let job = unsafe { CreateJobObjectW(None, PCWSTR::null()) }.ok()?;
        let process = HANDLE(child.as_raw_handle());
        // SAFETY: both handles are valid; `process` is borrowed from `child`.
        if unsafe { AssignProcessToJobObject(job, process) }.is_err() {
            // SAFETY: `job` was created above and is not used afterwards.
            unsafe {
                let _ = CloseHandle(job);
            }
            return None;
        }
        Some(Self(job.0 as isize))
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
        ProcessTree::configure(&mut cmd);
        let mut child = cmd.stdout(Stdio::piped()).spawn().expect("spawn");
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
        ProcessTree::configure(&mut cmd);
        let mut child = cmd.stdout(Stdio::piped()).spawn().expect("spawn");
        let tree = ProcessTree::attach(&child);
        let readers = spawn_readers(vec![(
            Box::new(child.stdout.take().unwrap()),
            Box::new(|_: &[u8]| {}),
        )]);
        thread::sleep(Duration::from_millis(500));

        let start = Instant::now();
        tree.kill(&mut child);
        // With the whole tree gone, the pipe closes and the reader finishes.
        assert!(readers.finish(Duration::from_secs(10)));
        assert!(start.elapsed() < Duration::from_secs(10));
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
