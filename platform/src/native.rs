//! The desktop side: re-exports and wrappers that change nothing.

/// `std::fs`, plus the probes `Path` offers, as functions (`Path::exists` and friends
/// cannot see the browser's files).
pub mod fs {
    pub use std::fs::*;
    use std::path::{Path, PathBuf};

    pub fn exists(path: impl AsRef<Path>) -> bool {
        path.as_ref().exists()
    }

    pub fn try_exists(path: impl AsRef<Path>) -> std::io::Result<bool> {
        path.as_ref().try_exists()
    }

    pub fn is_file(path: impl AsRef<Path>) -> bool {
        path.as_ref().is_file()
    }

    pub fn is_dir(path: impl AsRef<Path>) -> bool {
        path.as_ref().is_dir()
    }

    pub fn is_absolute(path: impl AsRef<Path>) -> bool {
        path.as_ref().is_absolute()
    }

    pub fn temp_dir() -> PathBuf {
        std::env::temp_dir()
    }
}

pub mod process {
    pub fn id() -> u32 {
        std::process::id()
    }

    pub fn exit(code: i32) -> ! {
        std::process::exit(code)
    }
}

pub mod task {
    use std::{
        future::Future,
        io,
        ops::ControlFlow,
        sync::mpsc::{Sender, channel},
        time::Duration,
    };

    /// Runs `step` on its own thread, again and again until it says to stop.
    pub fn spawn_steps(
        name: &str,
        mut step: impl FnMut() -> ControlFlow<()> + Send + 'static,
    ) -> io::Result<()> {
        spawn(name, move || while step().is_continue() {})
    }

    /// Runs `f` on its own thread.
    pub fn spawn(name: &str, f: impl FnOnce() + Send + 'static) -> io::Result<()> {
        std::thread::Builder::new()
            .name(name.to_string())
            .spawn(f)
            .map(drop)
    }

    /// Runs `future` to completion on its own thread.
    pub fn spawn_async(
        name: &str,
        future: impl Future<Output = ()> + Send + 'static,
    ) -> io::Result<()> {
        spawn(name, move || pollster::block_on(future))
    }

    pub fn sleep(duration: Duration) {
        std::thread::sleep(duration);
    }

    /// The sending end of a [`worker`]. The worker ends once this is dropped and every
    /// request already sent has been handled.
    pub struct Worker<T> {
        tx: Sender<T>,
    }

    impl<T> Worker<T> {
        /// Gives the request back if the worker is gone.
        pub fn send(&self, request: T) -> Result<(), T> {
            self.tx.send(request).map_err(|e| e.0)
        }
    }

    /// A worker that handles requests one at a time, in order. `step` may take further
    /// queued requests with its second argument, and stops the worker with `Break`.
    pub fn worker<T: Send + 'static>(
        name: &str,
        mut step: impl FnMut(T, &mut dyn FnMut() -> Option<T>) -> ControlFlow<()> + Send + 'static,
    ) -> io::Result<Worker<T>> {
        let (tx, rx) = channel::<T>();
        spawn(name, move || {
            while let Ok(request) = rx.recv() {
                if step(request, &mut || rx.try_recv().ok()).is_break() {
                    break;
                }
            }
        })?;
        Ok(Worker { tx })
    }
}

/// Native file dialogs. Each call blocks until the player answers.
#[cfg(feature = "desktop")]
pub mod dialog {
    use std::{io, path::Path};

    use crate::pick::Limits;
    pub use crate::pick::{Picked, Picking, Refusal, Refused};
    pub use rfd::FileDialog;

    /// Asks for one file. The answer is ready when this returns; `limits` are the
    /// browser's, which the desktop does not need.
    pub fn ask_for_file(dialog: FileDialog, _limits: Limits) -> Picking {
        Picking::answered(Picked {
            files: dialog.pick_file().into_iter().collect(),
            refused: Vec::new(),
        })
    }

    /// As [`ask_for_file`], for any number of files.
    pub fn ask_for_files(dialog: FileDialog, _limits: Limits) -> Picking {
        Picking::answered(Picked {
            files: dialog.pick_files().unwrap_or_default(),
            refused: Vec::new(),
        })
    }

    /// Call after writing the file a save dialog named. On disk it is already saved.
    pub fn finish_save(_path: &Path) -> io::Result<()> {
        Ok(())
    }

    /// Call when a picked file has been used. The player's own files stay.
    pub fn discard(_path: &Path) {}

    /// Files are dropped on the desktop window through the window itself.
    pub fn accept_drops(_limits: Option<Limits>) {}

    pub fn take_dropped() -> Option<Picked> {
        None
    }
}

/// Opens `url` in the player's browser.
#[cfg(feature = "desktop")]
pub fn open_url(url: &str) -> std::io::Result<()> {
    webbrowser::open(url)
}

#[cfg(feature = "desktop")]
pub mod http {
    use std::time::Duration;

    pub use crate::http_types::{Error, Method, Response};

    /// One request. Any HTTP status is a response; `Err` means no answer came.
    /// Natively this blocks while it runs and never pends.
    pub async fn request(
        method: Method,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        timeout: Duration,
    ) -> Result<Response, Error> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .http_status_as_error(false)
            .build()
            .into();
        let mut builder = ureq::http::Request::builder()
            .method(method.as_str())
            .uri(url);
        for (name, value) in headers {
            builder = builder.header(*name, *value);
        }
        let failed = |e: &dyn std::fmt::Display| Error::Unreachable(e.to_string());
        let request = builder
            .body(body.unwrap_or_default())
            .map_err(|e| failed(&e))?;
        let mut response = agent.run(request).map_err(|e| failed(&e))?;
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .map(|(n, v)| {
                let value = String::from_utf8_lossy(v.as_bytes()).into_owned();
                (n.as_str().to_string(), value)
            })
            .collect();
        let body = response.body_mut().read_to_vec().map_err(|e| failed(&e))?;
        Ok(Response {
            status,
            headers,
            body,
        })
    }
}
