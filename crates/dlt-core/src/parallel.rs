//! The same work on every note, on all the cores of the machine.
//!
//! Reading a note, typesetting its formulas and writing its page depend on the vault and on
//! nothing that the same work on another note changes. So the notes are shared out among
//! threads, and what comes back is in the order of the notes whatever thread did which: the
//! output is the same on a machine with one core and on one with many.

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::math;

/// The most threads that work at once. Each has a copy of KaTeX of its own, which takes a
/// moment to start and memory to keep, and past this number the work is no faster.
const MOST: usize = 16;

/// `work(i)` for every `i` below `count`, in that order, done on as many threads as the machine
/// has cores for the program. Each thread treats a formula as the calling thread does (see
/// [`math::adopt`]) and knows the figures that the vault's notes define.
///
/// A panic in `work` is passed on to the caller.
pub fn map<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let threads = std::thread::available_parallelism().map_or(1, usize::from).min(MOST).min(count);
    if threads < 2 {
        return (0..count).map(work).collect();
    }
    let mode = math::mode();
    let figures = dlt_figures::formula::share();
    // The threads take the next note that nobody has taken, so that one with many long notes
    // does not hold up the others.
    let next = AtomicUsize::new(0);
    let parts: Vec<Vec<(usize, T)>> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    math::adopt(&mode);
                    dlt_figures::formula::adopt(&figures);
                    let mut done = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= count {
                            break done;
                        }
                        done.push((i, work(i)));
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|worker| worker.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
            .collect()
    });
    let mut all: Vec<Option<T>> = (0..count).map(|_| None).collect();
    for (i, value) in parts.into_iter().flatten() {
        all[i] = Some(value);
    }
    all.into_iter()
        .map(|value| value.expect("every index was taken by one thread"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::map;

    #[test]
    fn the_answers_are_in_the_order_of_the_questions() {
        assert_eq!(map(1000, |i| i * i), (0..1000).map(|i| i * i).collect::<Vec<_>>());
        assert_eq!(map(1, |i| i + 1), vec![1]);
        assert!(map(0, |i| i).is_empty());
    }

    #[test]
    fn a_thread_treats_a_formula_as_the_caller_does() {
        // On its own thread, so that no other test is left with formulas that are not typeset.
        std::thread::spawn(|| {
            let typeset = map(64, |_| crate::math::render("a^2", false).unwrap());
            assert!(typeset.iter().all(|markup| markup.contains("katex-html")));
            crate::math::leave_untypeset();
            let source = map(64, |_| crate::math::render("a^2", false).unwrap());
            assert!(source.iter().all(|markup| markup == "<code class=\"katex\">a^2</code>"));
        })
        .join()
        .unwrap();
    }
}
