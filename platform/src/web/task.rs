//! One thread: "background" work is a task run on a later tick of the page's event loop,
//! never inside the caller.

use std::{
    cell::RefCell, collections::VecDeque, future::Future, io, ops::ControlFlow, rc::Rc,
    time::Duration,
};

use wasm_bindgen::{JsCast, closure::Closure};

/// Runs `f` on a later tick.
pub fn spawn(name: &str, f: impl FnOnce() + 'static) -> io::Result<()> {
    let failed = || io::Error::other(format!("could not schedule {name}"));
    let callback = Closure::once_into_js(f);
    web_sys::window()
        .ok_or_else(failed)?
        .set_timeout_with_callback(callback.unchecked_ref())
        .map(drop)
        .map_err(|_| failed())
}

pub fn spawn_async(_name: &str, future: impl Future<Output = ()> + 'static) -> io::Result<()> {
    wasm_bindgen_futures::spawn_local(future);
    Ok(())
}

/// The page must never wait: this does nothing.
pub fn sleep(_duration: Duration) {}

type Step<T> = Box<dyn FnMut(T, &mut dyn FnMut() -> Option<T>) -> ControlFlow<()>>;

struct Shared<T> {
    queue: RefCell<VecDeque<T>>,
    /// `None` once the worker has stopped.
    step: RefCell<Option<Step<T>>>,
}

/// The sending end of a [`worker`].
pub struct Worker<T> {
    shared: Rc<Shared<T>>,
}

impl<T: 'static> Worker<T> {
    /// Gives the request back if the worker is gone.
    pub fn send(&self, request: T) -> Result<(), T> {
        // A step that is running holds the borrow: the worker is alive.
        if self.shared.step.try_borrow().is_ok_and(|s| s.is_none()) {
            return Err(request);
        }
        self.shared.queue.borrow_mut().push_back(request);
        let shared = self.shared.clone();
        // One tick per request, so the page draws between them.
        if spawn("worker", move || run_one(&shared)).is_err() {
            return match self.shared.queue.borrow_mut().pop_back() {
                Some(request) => Err(request),
                None => Ok(()),
            };
        }
        Ok(())
    }
}

fn run_one<T>(shared: &Shared<T>) {
    let mut step = shared.step.borrow_mut();
    let Some(run) = step.as_mut() else { return };
    // `step` may have taken this tick's request already.
    let Some(request) = shared.queue.borrow_mut().pop_front() else {
        return;
    };
    let flow = run(request, &mut || shared.queue.borrow_mut().pop_front());
    if flow.is_break() {
        *step = None;
    }
}

/// A worker that handles requests one at a time, in order, each on a tick of its own.
pub fn worker<T: 'static>(
    _name: &str,
    step: impl FnMut(T, &mut dyn FnMut() -> Option<T>) -> ControlFlow<()> + 'static,
) -> io::Result<Worker<T>> {
    Ok(Worker {
        shared: Rc::new(Shared {
            queue: RefCell::default(),
            step: RefCell::new(Some(Box::new(step))),
        }),
    })
}
