use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;

use crate::system::System;
use crate::world::World;

struct WorkItem {
    system_idx: usize,
}

#[derive(Clone)]
struct SharedDeque {
    items: std::sync::Arc<Mutex<Vec<WorkItem>>>,
}

impl SharedDeque {
    fn new() -> Self {
        Self {
            items: std::sync::Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn push(&self, item: WorkItem) {
        let mut guard = self.items.lock().unwrap();
        guard.push(item);
    }

    fn pop_front(&self) -> Option<WorkItem> {
        let mut guard = self.items.lock().unwrap();
        if guard.is_empty() { None } else { Some(guard.remove(0)) }
    }

    fn pop_back(&self) -> Option<WorkItem> {
        let mut guard = self.items.lock().unwrap();
        guard.pop()
    }

}

pub struct WorkStealingScheduler {
    deques: Vec<SharedDeque>,
    num_threads: usize,
}

impl WorkStealingScheduler {
    pub fn new() -> Self {
        let num = std::cmp::max(1, std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4));

        let deques = (0..num).map(|_| SharedDeque::new()).collect();

        Self {
            deques,
            num_threads: num,
        }
    }

    pub fn num_threads(&self) -> usize {
        self.num_threads
    }

    pub fn run<'scope>(&self, world: &'scope World, graph: &[&'scope dyn System]) {
        let total = graph.len();
        if total == 0 { return; }

        for (i, _item) in graph.iter().enumerate() {
            self.deques[i % self.num_threads].push(WorkItem { system_idx: i });
        }

        let done = std::sync::Arc::new(AtomicUsize::new(0));
        let num_threads = self.num_threads;

        thread::scope(|s| {
            for id in 0..num_threads {
                let deques = self.deques.clone();
                let done = done.clone();

                s.spawn(move || {
                    loop {
                        let work = deques[id].pop_front();
                        let work = match work {
                            Some(w) => w,
                            None => {
                                let mut stolen = None;
                                for j in 0..num_threads {
                                    if j == id { continue; }
                                    if let Some(w) = deques[j].pop_back() {
                                        stolen = Some(w);
                                        break;
                                    }
                                }
                                match stolen {
                                    Some(w) => w,
                                    None => {
                                        if done.load(Ordering::Acquire) >= total {
                                            break;
                                        }
                                        thread::sleep(std::time::Duration::from_micros(100));
                                        continue;
                                    }
                                }
                            }
                        };

                        graph[work.system_idx].run(world);
                        done.fetch_add(1, Ordering::Release);
                    }
                });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestSystem;
    impl System for TestSystem {
        fn run(&self, _world: &World) {}
        fn name(&self) -> &'static str { "test" }
    }

    #[test]
    fn test_scheduler_creation() {
        let scheduler = WorkStealingScheduler::new();
        assert!(scheduler.num_threads() >= 1);
    }

    #[test]
    fn test_scheduler_run_empty() {
        let scheduler = WorkStealingScheduler::new();
        let world = World::new();
        let systems: Vec<&dyn System> = vec![];
        scheduler.run(&world, &systems);
    }

    #[test]
    fn test_scheduler_single_system() {
        let scheduler = WorkStealingScheduler::new();
        let world = World::new();
        let system = TestSystem;
        let systems: Vec<&dyn System> = vec![&system];
        scheduler.run(&world, &systems);
    }
}
