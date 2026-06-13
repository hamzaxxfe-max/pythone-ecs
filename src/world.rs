use std::collections::HashMap;
use crate::bitset::BitSet64;
use crate::component::{Component, ComponentId, ComponentRegistry, ComponentStorage, SparseSet};
use crate::entity::{Entity, EntityAllocator};


pub struct World {
    entity_alloc: EntityAllocator,
    pub registry: ComponentRegistry,
    pub storages: HashMap<ComponentId, Box<dyn ComponentStorage>>,
    pub entity_masks: Vec<BitSet64>,
}

impl World {
    pub fn new() -> Self {
        Self {
            entity_alloc: EntityAllocator::new(),
            registry: ComponentRegistry::new(),
            storages: HashMap::new(),
            entity_masks: Vec::new(),
        }
    }

    fn register_component<T: Component + Send + Sync>(&mut self) -> ComponentId {
        let cid = self.registry.register::<T>();
        if !self.storages.contains_key(&cid) {
            let storage: SparseSet<T> = SparseSet::new();
            self.storages.insert(cid, Box::new(storage));
        }
        cid
    }

    pub fn spawn(&mut self) -> Entity {
        self.entity_alloc.allocate()
    }

    pub fn add_component<T: Component + Send + Sync>(&mut self, entity: Entity, component: T) {
        let cid = self.register_component::<T>();
        if let Some(storage) = self.storages.get_mut(&cid) {
            if let Some(set) = storage.as_any_mut().downcast_mut::<SparseSet<T>>() {
                set.insert(entity, component);
                let idx = entity.index() as usize;
                if idx >= self.entity_masks.len() {
                    self.entity_masks.resize(idx + 1, BitSet64::new());
                }
                self.entity_masks[idx].set(cid.raw());
            }
        }
    }

    pub fn remove_component<T: Component + Send + Sync>(&mut self, entity: Entity) {
        if let Some(cid) = self.registry.id_of::<T>() {
            if let Some(storage) = self.storages.get_mut(&cid) {
                storage.remove(entity);
                let idx = entity.index() as usize;
                if idx < self.entity_masks.len() {
                    self.entity_masks[idx].clear(cid.raw());
                }
            }
        }
    }

    pub fn get<T: Component + Send + Sync>(&self, entity: Entity) -> Option<&T> {
        let cid = self.registry.id_of::<T>()?;
        let storage = self.storages.get(&cid)?;
        storage.as_any().downcast_ref::<SparseSet<T>>()?.get(entity)
    }

    pub fn get_mut<T: Component + Send + Sync>(&mut self, entity: Entity) -> Option<&mut T> {
        let cid = self.registry.id_of::<T>()?;
        let storage = self.storages.get_mut(&cid)?;
        storage.as_any_mut().downcast_mut::<SparseSet<T>>()?.get_mut(entity)
    }

    pub fn has<T: Component + Send + Sync>(&self, entity: Entity) -> bool {
        self.registry.id_of::<T>()
            .and_then(|cid| self.storages.get(&cid))
            .map(|s| s.has(entity))
            .unwrap_or(false)
    }

    pub fn is_alive(&self, entity: Entity) -> bool {
        self.entity_alloc.is_alive(entity)
    }

    pub fn despawn(&mut self, entity: Entity) {
        let idx = entity.index() as usize;
        if idx < self.entity_masks.len() {
            for (_key, storage) in self.storages.iter_mut() {
                if storage.has(entity) {
                    storage.remove(entity);
                }
            }
            self.entity_masks[idx] = BitSet64::new();
        }
        self.entity_alloc.deallocate(entity);
    }

    pub fn alive_count(&self) -> u32 {
        self.entity_alloc.alive_count()
    }

    pub fn entity_mask(&self, entity: Entity) -> BitSet64 {
        let idx = entity.index() as usize;
        if idx < self.entity_masks.len() {
            self.entity_masks[idx]
        } else {
            BitSet64::new()
        }
    }
}
