use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

pub trait Component: Sized + 'static {}

static NEXT_COMPONENT_ID: AtomicU32 = AtomicU32::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ComponentId(u32);

impl ComponentId {
    fn new() -> Self {
        let id = NEXT_COMPONENT_ID.fetch_add(1, Ordering::Relaxed);
        Self(id)
    }

    pub fn raw(&self) -> u32 {
        self.0
    }
}

pub struct ComponentRegistry {
    id_map: HashMap<TypeId, ComponentId>,
}

impl ComponentRegistry {
    pub fn new() -> Self {
        Self {
            id_map: HashMap::new(),
        }
    }

    pub fn register<T: Component>(&mut self) -> ComponentId {
        let tid = TypeId::of::<T>();
        *self.id_map.entry(tid).or_insert_with(ComponentId::new)
    }

    pub fn id_of<T: Component>(&self) -> Option<ComponentId> {
        self.id_map.get(&TypeId::of::<T>()).copied()
    }
}

pub trait ComponentStorage: Any + Send + Sync {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn remove(&mut self, entity: Entity);
    fn has(&self, entity: Entity) -> bool;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

use crate::entity::Entity;

pub struct SparseSet<T: Component> {
    dense: Vec<(Entity, T)>,
    sparse: Vec<u32>,
}

impl<T: Component> SparseSet<T> {
    pub fn new() -> Self {
        Self {
            dense: Vec::new(),
            sparse: Vec::new(),
        }
    }

    pub fn insert(&mut self, entity: Entity, component: T) {
        let idx = entity.index() as usize;
        if idx >= self.sparse.len() {
            self.sparse.resize(idx + 1, u32::MAX);
        }
        let slot = &mut self.sparse[idx];
        if *slot != u32::MAX {
            self.dense[*slot as usize] = (entity, component);
        } else {
            *slot = self.dense.len() as u32;
            self.dense.push((entity, component));
        }
    }

    pub fn remove(&mut self, entity: Entity) {
        let idx = entity.index() as usize;
        if idx >= self.sparse.len() {
            return;
        }
        let slot = self.sparse[idx];
        if slot == u32::MAX {
            return;
        }
        let last = self.dense.len() - 1;
        if slot as usize != last {
            let (last_entity, _) = &self.dense[last];
            self.sparse[last_entity.index() as usize] = slot;
            self.dense.swap_remove(slot as usize);
        } else {
            self.dense.pop();
        }
        self.sparse[idx] = u32::MAX;
    }

    pub fn get(&self, entity: Entity) -> Option<&T> {
        let idx = entity.index() as usize;
        if idx >= self.sparse.len() {
            return None;
        }
        let slot = self.sparse[idx];
        if slot == u32::MAX {
            return None;
        }
        Some(&self.dense[slot as usize].1)
    }

    pub fn get_mut(&mut self, entity: Entity) -> Option<&mut T> {
        let idx = entity.index() as usize;
        if idx >= self.sparse.len() {
            return None;
        }
        let slot = self.sparse[idx];
        if slot == u32::MAX {
            return None;
        }
        Some(&mut self.dense[slot as usize].1)
    }

    pub fn has(&self, entity: Entity) -> bool {
        let idx = entity.index() as usize;
        idx < self.sparse.len() && self.sparse[idx] != u32::MAX
    }

    pub fn iter(&self) -> impl Iterator<Item = (Entity, &T)> + '_ {
        self.dense.iter().map(|(e, c)| (*e, c))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Entity, &mut T)> + '_ {
        self.dense.iter_mut().map(|(e, c)| (*e, c))
    }

    pub fn components(&self) -> &[T] {
        unsafe {
            let ptr = self.dense.as_ptr() as *const (Entity, T);
            let comp_ptr = &(*ptr).1 as *const T;
            std::slice::from_raw_parts(comp_ptr, self.dense.len())
        }
    }

    pub fn clear(&mut self) {
        self.dense.clear();
        self.sparse.clear();
    }

    pub fn len(&self) -> usize {
        self.dense.len()
    }
}

impl<T: Component + Send + Sync> ComponentStorage for SparseSet<T> {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn remove(&mut self, entity: Entity) {
        self.remove(entity)
    }

    fn has(&self, entity: Entity) -> bool {
        self.has(entity)
    }

    fn len(&self) -> usize {
        self.len()
    }
}
