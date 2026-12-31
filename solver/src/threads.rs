//! Spreads work over all threads.

use std::sync::Mutex;
use std::thread;

/// Does `work` for each item, and returns the results in the order of the items. Every item
/// comes with its size, and the biggest go first, so that all threads finish at about the
/// same time. `begin` makes what a thread needs for its work.
pub fn on_all_threads<S, T: Send, R: Send>(
    threads: usize,
    items: Vec<(usize, T)>,
    begin: impl Fn() -> S + Sync,
    work: impl Fn(&mut S, usize, T) -> R + Sync,
) -> Vec<R> {
    let mut todo: Vec<_> = items.into_iter().enumerate().collect();
    todo.sort_by_key(|(_, (size, _))| *size);
    let todo = Mutex::new(todo);
    let results = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let mut state = begin();
                let mut done = Vec::new();
                loop {
                    let next = todo.lock().unwrap().pop();
                    let Some((i, (_, item))) = next else { break };
                    done.push((i, work(&mut state, i, item)));
                }
                results.lock().unwrap().extend(done);
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|(i, _)| *i);
    results.into_iter().map(|(_, result)| result).collect()
}
