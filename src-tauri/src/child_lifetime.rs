//! Ends helper processes together with Aurora.
//!
//! Dropping a `std::process::Child` leaves the process running, and killing it
//! leaves its own children running. On Windows, a job object covers the whole
//! tree: Windows ends every process in it when Aurora's handle closes, which
//! also happens when Aurora crashes or is ended from Task Manager.

#[cfg(windows)]
mod platform {
    use std::{
        os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::Child,
        sync::OnceLock,
    };
    use windows::{
        Win32::{
            Foundation::HANDLE,
            System::JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
                SetInformationJobObject,
            },
        },
        core::PCWSTR,
    };

    /// Ends its processes, and everything they started, when dropped.
    pub(super) struct Job(OwnedHandle);

    impl Job {
        pub(super) fn new() -> windows::core::Result<Self> {
            // SAFETY: the new handle is owned only by this Job, and the limits
            // outlive the call that reads them.
            unsafe {
                let handle = CreateJobObjectW(None, PCWSTR::null())?;
                let job = Self(OwnedHandle::from_raw_handle(handle.0));
                let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
                limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                SetInformationJobObject(
                    handle,
                    JobObjectExtendedLimitInformation,
                    (&raw const limits).cast(),
                    size_of_val(&limits) as u32,
                )?;
                Ok(job)
            }
        }

        pub(super) fn add(&self, child: &Child) -> windows::core::Result<()> {
            // SAFETY: both handles stay open for the duration of the call.
            unsafe {
                AssignProcessToJobObject(
                    HANDLE(self.0.as_raw_handle()),
                    HANDLE(child.as_raw_handle()),
                )
            }
        }
    }

    pub(crate) fn end_with_aurora(child: &Child) {
        // Never dropped: Windows closes the handle when Aurora's process ends.
        static JOB: OnceLock<Option<Job>> = OnceLock::new();
        let job = JOB.get_or_init(|| {
            Job::new()
                .inspect_err(|error| eprintln!("Aurora could not create its job object: {error}"))
                .ok()
        });
        if let Some(job) = job
            && let Err(error) = job.add(child)
        {
            eprintln!("Aurora could not tie a helper process to its own lifetime: {error}");
        }
    }
}

#[cfg(not(windows))]
mod platform {
    /// Other platforms rely on `AssistantRuns::stop_all` at exit.
    pub(crate) fn end_with_aurora(_: &std::process::Child) {}
}

pub(crate) use platform::end_with_aurora;

#[cfg(all(test, windows))]
mod tests {
    use super::platform::Job;
    use std::{
        io::{BufRead, BufReader, Read},
        process::{Command, Stdio},
        sync::mpsc,
        time::Duration,
    };

    #[test]
    fn closing_the_job_ends_the_child_and_its_own_children() {
        let mut child = Command::new("cmd.exe")
            .args(["/d", "/c", "ping -n 60 127.0.0.1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let job = Job::new().unwrap();
        job.add(&child).unwrap();
        // ping's first output proves that the grandchild is running.
        let mut output = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        while line.trim().is_empty() {
            line.clear();
            assert_ne!(output.read_line(&mut line).unwrap(), 0);
        }

        drop(job);

        // The pipe reaches its end only once cmd and ping have both ended.
        let (send, receive) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = output.read_to_end(&mut Vec::new());
            let _ = send.send(());
        });
        receive.recv_timeout(Duration::from_secs(10)).unwrap();
        child.wait().unwrap();
    }
}
