use std::alloc::Layout;
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct ArenaAllocator {
    memory: UnsafeCell<Vec<u8>>,
    offset: AtomicUsize,
}

impl ArenaAllocator {
    pub fn new(capacity: usize) -> Self {
        Self {
            memory: UnsafeCell::new(Vec::with_capacity(capacity)),
            offset: AtomicUsize::new(0),
        }
    }

    pub fn alloc(&self, layout: Layout) -> *mut u8 {
        let size = layout.size();
        let align = layout.align();
        let offset = self.offset.fetch_add(size, Ordering::AcqRel);
        let aligned = (offset + align - 1) & !(align - 1);
        let mem = unsafe { &mut *self.memory.get() };
        if aligned + size > mem.capacity() {
            mem.resize(aligned + size, 0);
        }
        unsafe { mem.as_mut_ptr().add(aligned) }
    }

    pub fn reset(&self) {
        self.offset.store(0, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arena_alloc() {
        let arena = ArenaAllocator::new(4096);
        let layout = Layout::new::<u64>();
        let ptr = arena.alloc(layout);
        assert!(!ptr.is_null());
        unsafe { *(ptr as *mut u64) = 42 };
        assert_eq!(unsafe { *(ptr as *mut u64) }, 42);
    }
}
