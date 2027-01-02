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

    /// An [`async_worker`] is a thread here, so it is a [`Worker`].
    pub type AsyncWorker<T> = Worker<T>;

    /// A [`worker`] whose requests are handled by a future, one at a time, in order. The
    /// thread blocks on each; futures of this crate never pend here.
    pub fn async_worker<T: Send + 'static>(
        name: &str,
        mut step: impl AsyncFnMut(T) -> ControlFlow<()> + Send + 'static,
    ) -> io::Result<AsyncWorker<T>> {
        worker(name, move |request, _| pollster::block_on(step(request)))
    }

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

/// What to tell the player when [`open_url`] fails.
#[cfg(feature = "desktop")]
pub const OPEN_URL_FAILED: &str = "Could not open your browser";

/// Opens `url` in the player's browser.
#[cfg(feature = "desktop")]
pub fn open_url(url: &str) -> std::io::Result<()> {
    webbrowser::open(url)
}

#[cfg(feature = "desktop")]
pub mod http {
    use std::{sync::LazyLock, time::Duration};

    pub use crate::http_types::{Error, Method, Response};

    /// One connection pool for the whole program, so that connections are used again.
    static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
        ureq::Agent::config_builder()
            .http_status_as_error(false)
            // A signed request goes to the address asked and nowhere else.
            .max_redirects(0)
            .build()
            .into()
    });

    /// One request. Any HTTP status is a response, a redirect included (it is never
    /// followed); `Err` means no answer came. `timeout` covers the whole exchange and an
    /// answer body over `max_body` bytes is no answer. Natively this blocks while it runs and
    /// never pends.
    pub async fn request(
        method: Method,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        timeout: Duration,
        max_body: u64,
    ) -> Result<Response, Error> {
        let mut builder = ureq::http::Request::builder()
            .method(method.as_str())
            .uri(url);
        for (name, value) in headers {
            builder = builder.header(*name, *value);
        }
        let bad = |e: &dyn std::fmt::Display| Error::BadAddress(e.to_string());
        let result = match body {
            Some(body) => {
                let request = builder.body(body).map_err(|e| bad(&e))?;
                let request = AGENT
                    .configure_request(request)
                    .timeout_global(Some(timeout))
                    .build();
                AGENT.run(request)
            }
            None => {
                let request = builder.body(()).map_err(|e| bad(&e))?;
                let request = AGENT
                    .configure_request(request)
                    .timeout_global(Some(timeout))
                    .build();
                AGENT.run(request)
            }
        };
        let failed = |e: ureq::Error| match e {
            ureq::Error::BadUri(e) => Error::BadAddress(e),
            e => Error::Unreachable(e.to_string()),
        };
        let mut response = result.map_err(failed)?;
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .map(|(n, v)| {
                let value = String::from_utf8_lossy(v.as_bytes()).into_owned();
                (n.as_str().to_string(), value)
            })
            .collect();
        let body = response
            .body_mut()
            .with_config()
            .limit(max_body)
            .read_to_vec()
            .map_err(failed)?;
        Ok(Response {
            status,
            headers,
            body,
        })
    }
}

#[cfg(all(test, feature = "desktop"))]
mod tests {
    use std::{
        io::{Read, Write},
        net::TcpListener,
        ops::ControlFlow,
        sync::mpsc::channel,
        time::Duration,
    };

    use super::{http, task};

    /// A server that gives `response` to one request; returns its address.
    fn one_answer(response: String) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            if let Ok((mut s, _)) = listener.accept() {
                let _ = s.read(&mut [0; 4096]);
                let _ = s.write_all(response.as_bytes());
            }
        });
        url
    }

    fn get(url: &str, max_body: u64) -> Result<http::Response, http::Error> {
        pollster::block_on(http::request(
            http::Method::Get,
            url,
            &[],
            None,
            Duration::from_secs(5),
            max_body,
        ))
    }

    #[test]
    fn an_answer_over_the_limit_is_no_answer() {
        let ok = "HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nfour";
        assert_eq!(get(&one_answer(ok.into()), 4).unwrap().body, b"four");
        assert!(matches!(
            get(&one_answer(ok.into()), 3),
            Err(http::Error::Unreachable(_))
        ));
    }

    #[test]
    fn a_redirect_is_the_answer_and_an_error_status_is_one_too() {
        let moved = "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:9/\r\n\
                     Content-Length: 0\r\nConnection: close\r\n\r\n";
        assert_eq!(get(&one_answer(moved.into()), 10).unwrap().status, 302);
        let missing = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        assert_eq!(get(&one_answer(missing.into()), 10).unwrap().status, 404);
        assert!(matches!(
            get("not an address", 10),
            Err(http::Error::BadAddress(_) | http::Error::Unreachable(_))
        ));
    }

    #[test]
    fn an_async_worker_handles_one_request_at_a_time_in_order() {
        let (done, results) = channel();
        let mut total = 0;
        let worker = task::async_worker("test", async move |n: u32| {
            std::future::ready(()).await;
            total += n;
            done.send(total).unwrap();
            ControlFlow::Continue(())
        })
        .unwrap();
        for n in [1, 2, 3] {
            worker.send(n).unwrap();
        }
        drop(worker);
        assert_eq!(results.iter().collect::<Vec<_>>(), [1, 3, 6]);
    }
}
