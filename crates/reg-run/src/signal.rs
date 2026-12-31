//! A flag the given signals set, for the commands that must stop what they started
//! before they exit: `reg-run local` (the job's process group), `reg-run connect`
//! (its tunnel), and `packages` and `update` (their own ssh session).

use std::io::Write as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::signal::unix::{SignalKind, signal};

/// How long a command [`flag_or_end`] watches has to stop by itself.
const GRACE: Duration = Duration::from_secs(7);

/// A flag set once any of `kinds` arrives. The handlers are in place when this
/// returns, so no signal after it takes its default action.
///
/// # Panics
/// When the signal runtime or a handler cannot be set up, which only resource
/// exhaustion causes.
#[must_use]
pub fn flag_on(kinds: &[SignalKind]) -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    let set = flag.clone();
    on(kinds, move |_| set.store(true, Ordering::Relaxed));
    flag
}

/// [`flag_on`] for a command with steps that can block without looking at the flag
/// (`connect`): `end`, which exits the process, runs [`GRACE`] after the first signal,
/// or at once on a Ctrl-C after it.
///
/// # Panics
/// As [`flag_on`].
pub(crate) fn flag_or_end(
    kinds: &[SignalKind],
    end: impl Fn() + Clone + Send + 'static,
) -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    let set = flag.clone();
    on(kinds, move |kind| {
        if !set.swap(true, Ordering::Relaxed) {
            let end = end.clone();
            std::thread::spawn(move || {
                std::thread::sleep(GRACE);
                end();
            });
        } else if kind == SignalKind::interrupt() {
            end();
        }
    });
    flag
}

/// Calls `heard` for each of `kinds` as it arrives, for as long as the process runs.
fn on(kinds: &[SignalKind], heard: impl Fn(SignalKind) + Clone + Send + 'static) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a signal runtime");
    let streams: Vec<_> = {
        let _context = runtime.enter();
        kinds
            .iter()
            .map(|&kind| (kind, signal(kind).expect("a signal handler")))
            .collect()
    };
    std::thread::spawn(move || {
        runtime.block_on(async move {
            let mut waits = tokio::task::JoinSet::new();
            for (kind, mut stream) in streams {
                let heard = heard.clone();
                waits.spawn(async move {
                    while stream.recv().await.is_some() {
                        heard(kind);
                    }
                });
            }
            waits.join_all().await;
        });
    });
}

/// Prints `prompt` and reads one line of stdin: empty at the end of input, `None`
/// once stopped (a Ctrl-C at the prompt), the prompt's line then ended.
pub(crate) fn prompt(prompt: &str, stop: &AtomicBool) -> Result<Option<String>, String> {
    print!("{prompt}");
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    let Some(answered) = until_stopped(stop, || {
        let mut answer = String::new();
        std::io::stdin().read_line(&mut answer).map(|_| answer)
    }) else {
        println!();
        return Ok(None);
    };
    answered.map(Some).map_err(|e| e.to_string())
}

/// Runs `work` on a thread of its own and waits for it, or for `stop`: a blocking
/// read or request a signal does not interrupt. `None` once stopped; the thread is
/// left to end with the process.
pub fn until_stopped<T: Send + 'static>(
    stop: &AtomicBool,
    work: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (done, result) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = done.send(work());
    });
    loop {
        if stop.load(Ordering::Relaxed) {
            return None;
        }
        if let Ok(value) = result.recv_timeout(Duration::from_millis(100)) {
            return Some(value);
        }
    }
}
