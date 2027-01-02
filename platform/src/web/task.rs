//! One thread: "background" work is a task run on a later tick of the page's event loop,
//! never inside the caller.

use std::{
    collections::VecDeque,
    future::Future,
    io,
    ops::ControlFlow,
    sync::{Arc, Mutex, MutexGuard, TryLockError},
    time::Duration,
};

use futures_channel::mpsc::{UnboundedSender, unbounded};
use futures_util::StreamExt;
use wasm_bindgen::{JsCast, closure::Closure};

/// Runs `f` on a later tick.
pub fn spawn(name: &str, f: impl FnOnce() + Send + 'static) -> io::Result<()> {
    let failed = || io::Error::other(format!("could not schedule {name}"));
    let callback = Closure::once_into_js(f);
    web_sys::window()
        .ok_or_else(failed)?
        .set_timeout_with_callback(callback.unchecked_ref())
        .map(drop)
        .map_err(|_| failed())
}

/// Runs `step` until it says to stop, each time on a later tick: a long job done a piece
/// at a time, so that the page draws and answers in between.
pub fn spawn_steps(
    name: &str,
    mut step: impl FnMut() -> ControlFlow<()> + Send + 'static,
) -> io::Result<()> {
    let again = name.to_string();
    spawn(name, move || {
        if step().is_continue()
            && let Err(e) = spawn_steps(&again, step)
        {
            log::error!("{e}");
        }
    })
}

pub fn spawn_async(_name: &str, future: impl Future<Output = ()> + 'static) -> io::Result<()> {
    wasm_bindgen_futures::spawn_local(future);
    Ok(())
}

/// The page must never wait: this does nothing.
pub fn sleep(_duration: Duration) {}

/// Resolves on a later tick: what is on screen can be drawn first.
async fn next_tick() {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback(&resolve);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

/// The sending end of an [`async_worker`].
pub struct AsyncWorker<T> {
    queue: UnboundedSender<T>,
}

impl<T> AsyncWorker<T> {
    /// Gives the request back if the worker is gone.
    pub fn send(&self, request: T) -> Result<(), T> {
        self.queue
            .unbounded_send(request)
            .map_err(|e| e.into_inner())
    }
}

/// Handles requests with a future each, one at a time and in order: the next one starts when
/// the one before is done, however long it waits. As natively, it ends once the sender is
/// dropped and what was sent has been handled, or when `step` says `Break`.
pub fn async_worker<T: Send + 'static>(
    _name: &str,
    mut step: impl AsyncFnMut(T) -> ControlFlow<()> + Send + 'static,
) -> io::Result<AsyncWorker<T>> {
    let (queue, mut requests) = unbounded();
    wasm_bindgen_futures::spawn_local(async move {
        while let Some(request) = requests.next().await {
            next_tick().await;
            if step(request).await.is_break() {
                break;
            }
        }
    });
    Ok(AsyncWorker { queue })
}

// `Send` as natively, although there is one thread: owners of a `Worker` move it into
// closures that must be `Send`.
type Step<T> = Box<dyn FnMut(T, &mut dyn FnMut() -> Option<T>) -> ControlFlow<()> + Send>;

struct Shared<T> {
    queue: Mutex<VecDeque<T>>,
    /// `None` once the worker has stopped.
    step: Mutex<Option<Step<T>>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// The sending end of a [`worker`].
pub struct Worker<T> {
    shared: Arc<Shared<T>>,
}

impl<T: Send + 'static> Worker<T> {
    /// Gives the request back if the worker is gone.
    pub fn send(&self, request: T) -> Result<(), T> {
        // A step that is running holds the lock: the worker is alive.
        let stopped = match self.shared.step.try_lock() {
            Ok(step) => step.is_none(),
            Err(TryLockError::Poisoned(step)) => step.into_inner().is_none(),
            Err(TryLockError::WouldBlock) => false,
        };
        if stopped {
            return Err(request);
        }
        lock(&self.shared.queue).push_back(request);
        let shared = self.shared.clone();
        // One tick per request, so the page draws between them.
        if spawn("worker", move || run_one(&shared)).is_err() {
            return match lock(&self.shared.queue).pop_back() {
                Some(request) => Err(request),
                None => Ok(()),
            };
        }
        Ok(())
    }
}

fn run_one<T>(shared: &Shared<T>) {
    let mut step = lock(&shared.step);
    let Some(run) = step.as_mut() else { return };
    // `step` may have taken this tick's request already.
    let Some(request) = lock(&shared.queue).pop_front() else {
        return;
    };
    let flow = run(request, &mut || lock(&shared.queue).pop_front());
    if flow.is_break() {
        *step = None;
    }
}

/// A worker that handles requests one at a time, in order, each on a tick of its own.
pub fn worker<T: Send + 'static>(
    _name: &str,
    step: impl FnMut(T, &mut dyn FnMut() -> Option<T>) -> ControlFlow<()> + Send + 'static,
) -> io::Result<Worker<T>> {
    Ok(Worker {
        shared: Arc::new(Shared {
            queue: Mutex::default(),
            step: Mutex::new(Some(Box::new(step))),
        }),
    })
}
