// SPDX-License-Identifier: GPL-2.0-or-later
//! The Store package's OpenRGB service (Windows, SYSTEM). OpenRGB can be a service itself, but
//! then it ignores its arguments and writes its settings beside its exe, which a package
//! forbids. So this service runs it as an ordinary headless server with `--config`.

#[cfg(windows)]
fn main() {
    if let Err(e) = win::dispatch() {
        eprintln!("freergb-openrgbd runs only as a service ({e})");
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("freergb-openrgbd is for the Windows Store package.");
    std::process::exit(1);
}

#[cfg(windows)]
mod win {
    use freergb_openrgbd::{args, config_dir, Restarts, PORT, SERVICE};
    use std::net::{Ipv4Addr, SocketAddr, TcpStream};
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
    use std::time::{Duration, Instant};
    use windows_service::service::{
        ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus,
        ServiceType,
    };
    use windows_service::service_control_handler::{self, ServiceControlHandlerResult};
    use windows_service::{define_windows_service, service_dispatcher};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    /// How often to look whether another OpenRGB has given up the port.
    const PORT_TAKEN: Duration = Duration::from_secs(15);

    define_windows_service!(ffi_main, service_main);

    pub fn dispatch() -> windows_service::Result<()> {
        service_dispatcher::start(SERVICE, ffi_main)
    }

    fn service_main(_args: Vec<std::ffi::OsString>) {
        let (tx, stop) = channel();
        let handler = move |c| match c {
            ServiceControl::Stop | ServiceControl::Shutdown => {
                let _ = tx.send(());
                ServiceControlHandlerResult::NoError
            }
            ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
            _ => ServiceControlHandlerResult::NotImplemented,
        };
        let Ok(status) = service_control_handler::register(SERVICE, handler) else {
            return;
        };
        let report = |state, accept, code| {
            let _ = status.set_service_status(ServiceStatus {
                service_type: ServiceType::OWN_PROCESS,
                current_state: state,
                controls_accepted: accept,
                exit_code: ServiceExitCode::Win32(code),
                checkpoint: 0,
                wait_hint: Duration::from_secs(5),
                process_id: None,
            });
        };
        report(
            ServiceState::Running,
            ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN,
            0,
        );
        // The code shows in Event Viewer (Service Control Manager).
        let code = match run(&stop) {
            Ok(()) => 0,
            Err(e) => e.raw_os_error().unwrap_or(1) as u32,
        };
        report(ServiceState::Stopped, ServiceControlAccept::empty(), code);
    }

    /// Waits; true when the service was told to stop.
    fn stopped(stop: &Receiver<()>, wait: Duration) -> bool {
        !matches!(stop.recv_timeout(wait), Err(RecvTimeoutError::Timeout))
    }

    fn run(stop: &Receiver<()>) -> std::io::Result<()> {
        let exe = std::env::current_exe()?;
        let openrgb = exe.with_file_name("openrgb").join("OpenRGB.exe");
        let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        let config = config_dir(
            std::env::var_os("APPDATA").map(PathBuf::from),
            Path::new(&windows),
        );
        // OpenRGB refuses a --config that is not there.
        std::fs::create_dir_all(&config)?;
        let job = job::Job::new()?;
        let mut restarts = Restarts::default();
        loop {
            // Another OpenRGB (the user's own, or the installer's service) has the port and the
            // devices; two at once would fight over them.
            if port_taken() {
                if stopped(stop, PORT_TAKEN) {
                    return Ok(());
                }
                continue;
            }
            let started = Instant::now();
            let mut child = Command::new(&openrgb)
                .args(args(&config))
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()?;
            if let Err(e) = job.add(&child) {
                end(&mut child);
                return Err(e);
            }
            while child.try_wait()?.is_none() {
                if stopped(stop, Duration::from_millis(500)) {
                    end(&mut child);
                    return Ok(());
                }
            }
            if stopped(stop, restarts.after(started.elapsed())) {
                return Ok(());
            }
        }
    }

    /// OpenRGB saves a setting when it changes, so nothing is lost by ending it.
    fn end(child: &mut Child) {
        let _ = child.kill();
        let _ = child.wait();
    }

    fn port_taken() -> bool {
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, PORT));
        TcpStream::connect_timeout(&addr, Duration::from_millis(500)).is_ok()
    }

    /// Ends OpenRGB when this process ends in any way, so a crash of the service leaves no
    /// orphan holding the port and the devices.
    #[allow(unsafe_code)]
    mod job {
        use std::io::{Error, Result};
        use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
        use std::process::Child;
        use windows_sys::Win32::System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
            SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        };

        pub struct Job(OwnedHandle);

        impl Job {
            pub fn new() -> Result<Job> {
                // SAFETY: no attributes and no name; a non-null result is a handle we own.
                let job = unsafe {
                    let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                    if h.is_null() {
                        return Err(Error::last_os_error());
                    }
                    OwnedHandle::from_raw_handle(h)
                };
                let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                // SAFETY: `info` is the structure this information class takes, with its size.
                let ok = unsafe {
                    SetInformationJobObject(
                        job.as_raw_handle(),
                        JobObjectExtendedLimitInformation,
                        std::ptr::from_ref(&info).cast(),
                        std::mem::size_of_val(&info) as u32,
                    )
                };
                if ok == 0 {
                    return Err(Error::last_os_error());
                }
                Ok(Job(job))
            }

            pub fn add(&self, child: &Child) -> Result<()> {
                // SAFETY: both handles are open for the length of the call.
                let ok = unsafe {
                    AssignProcessToJobObject(self.0.as_raw_handle(), child.as_raw_handle())
                };
                if ok == 0 {
                    return Err(Error::last_os_error());
                }
                Ok(())
            }
        }
    }
}
