use crate::component::{Component, SparseSet};
use crate::entity::Entity;
use crate::world::World;

pub struct Query<'a, T: Component> {
    set: &'a SparseSet<T>,
}

impl<'a, T: Component + Send + Sync> Query<'a, T> {
    pub fn new(world: &'a World) -> Option<Self> {
        let cid = world.registry.id_of::<T>()?;
        let storage = world.storages.get(&cid)?;
        let set = storage.as_any().downcast_ref::<SparseSet<T>>()?;
        Some(Self { set })
    }

    pub fn iter(&self) -> impl Iterator<Item = (Entity, &'a T)> + '_ {
        self.set.iter()
    }
}

pub struct QueryMut<'a, T: Component> {
    set: &'a mut SparseSet<T>,
}

impl<'a, T: Component + Send + Sync> QueryMut<'a, T> {
    pub fn new(world: &'a mut World) -> Option<Self> {
        let cid = world.registry.id_of::<T>()?;
        let storage = world.storages.get_mut(&cid)?;
        let set = storage.as_any_mut().downcast_mut::<SparseSet<T>>()?;
        Some(Self { set })
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Entity, &mut T)> + '_ {
        self.set.iter_mut()
    }
}

pub struct QueryTwo<'a, A: Component, B: Component> {
    set_a: &'a SparseSet<A>,
    set_b: &'a SparseSet<B>,
    entities_a: Vec<Entity>,
}

impl<'a, A: Component + Send + Sync, B: Component + Send + Sync> QueryTwo<'a, A, B> {
    pub fn new(world: &'a World) -> Option<Self> {
        let cid_a = world.registry.id_of::<A>()?;
        let cid_b = world.registry.id_of::<B>()?;
        let storage_a = world.storages.get(&cid_a)?;
        let storage_b = world.storages.get(&cid_b)?;
        let set_a = storage_a.as_any().downcast_ref::<SparseSet<A>>()?;
        let set_b = storage_b.as_any().downcast_ref::<SparseSet<B>>()?;
        let entities_a: Vec<Entity> = set_a.iter()
            .filter(|(e, _)| {
                let idx = e.index() as usize;
                idx < world.entity_masks.len() && world.entity_masks[idx].has(cid_b.raw())
            })
            .map(|(e, _)| e)
            .collect();
        Some(Self { set_a, set_b, entities_a })
    }

    pub fn iter(&self) -> impl Iterator<Item = (Entity, &A, &B)> + '_ {
        self.entities_a.iter().filter_map(move |e| {
            let a = self.set_a.get(*e)?;
            let b = self.set_b.get(*e)?;
            Some((*e, a, b))
        })
    }
}
