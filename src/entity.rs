use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Entity(u64);

impl Entity {
    pub const DANGLING: Entity = Entity(u64::MAX);

    #[inline]
    pub fn new(index: u32, generation: u32) -> Self {
        Self(index as u64 | (generation as u64) << 32)
    }

    #[inline]
    pub fn index(&self) -> u32 {
        self.0 as u32
    }

    #[inline]
    pub fn generation(&self) -> u32 {
        (self.0 >> 32) as u32
    }

    #[inline]
    pub fn id(&self) -> u64 {
        self.0
    }

    #[inline]
    pub fn is_dangling(&self) -> bool {
        *self == Self::DANGLING
    }
}

#[derive(Clone, Copy)]
pub struct EntityMeta {
    pub generation: u32,
    pub alive: bool,
}

pub struct EntityAllocator {
    meta: Vec<EntityMeta>,
    free: Vec<u32>,
    next_id: AtomicU32,
}

impl EntityAllocator {
    pub fn new() -> Self {
        Self {
            meta: Vec::new(),
            free: Vec::new(),
            next_id: AtomicU32::new(0),
        }
    }

    pub fn allocate(&mut self) -> Entity {
        if let Some(index) = self.free.pop() {
            let meta = &mut self.meta[index as usize];
            meta.alive = true;
            Entity::new(index, meta.generation)
        } else {
            let index = self.next_id.fetch_add(1, Ordering::AcqRel);
            assert!(index < u32::MAX, "Entity index overflow");
            self.meta.push(EntityMeta {
                generation: 0,
                alive: true,
            });
            Entity::new(index, 0)
        }
    }

    pub fn deallocate(&mut self, entity: Entity) {
        let idx = entity.index() as usize;
        if let Some(meta) = self.meta.get_mut(idx) {
            meta.alive = false;
            meta.generation = meta.generation.wrapping_add(1);
            self.free.push(entity.index());
        }
    }

    pub fn is_alive(&self, entity: Entity) -> bool {
        self.meta
            .get(entity.index() as usize)
            .map(|m| m.alive && m.generation == entity.generation())
            .unwrap_or(false)
    }

    pub fn alive_count(&self) -> u32 {
        self.meta.iter().filter(|m| m.alive).count() as u32
    }
}
