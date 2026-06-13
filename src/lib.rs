pub mod bitset;
pub mod component;
pub mod entity;
pub mod system;
pub mod scheduler;
pub mod alloc;
pub mod query;
pub mod world;

pub use bitset::BitSet64;
pub use component::Component;
pub use entity::Entity;
pub use system::{System, SystemMut};
pub use scheduler::WorkStealingScheduler;
pub use world::World;
pub use query::{Query, QueryMut, QueryTwo};

#[cfg(test)]
mod tests {
    use crate::*;

    struct Position {
        x: f32,
        y: f32,
    }

    struct Velocity {
        x: f32,
        y: f32,
    }

    impl Component for Position {}
    impl Component for Velocity {}

    #[test]
    fn test_entity_spawn_despawn() {
        let mut world = World::new();
        let e = world.spawn();
        assert!(world.is_alive(e));
        world.despawn(e);
        assert!(!world.is_alive(e));
    }

    #[test]
    fn test_add_get_component() {
        let mut world = World::new();
        let e = world.spawn();
        world.add_component(e, Position { x: 10.0, y: 20.0 });
        let pos = world.get::<Position>(e);
        assert!(pos.is_some());
        assert_eq!(pos.unwrap().x, 10.0);
    }

    #[test]
    fn test_remove_component() {
        let mut world = World::new();
        let e = world.spawn();
        world.add_component(e, Position { x: 1.0, y: 2.0 });
        assert!(world.has::<Position>(e));
        world.remove_component::<Position>(e);
        assert!(!world.has::<Position>(e));
    }

    #[test]
    fn test_mutate_component() {
        let mut world = World::new();
        let e = world.spawn();
        world.add_component(e, Position { x: 0.0, y: 0.0 });
        if let Some(pos) = world.get_mut::<Position>(e) {
            pos.x = 100.0;
        }
        assert_eq!(world.get::<Position>(e).unwrap().x, 100.0);
    }

    #[test]
    fn test_generation_reuse() {
        let mut world = World::new();
        let e1 = world.spawn();
        let _e2 = world.spawn();
        world.despawn(e1);
        let e3 = world.spawn();
        assert_ne!(e3.generation(), e1.generation());
    }

    #[test]
    fn test_entity_mask() {
        let mut world = World::new();
        let e = world.spawn();
        world.add_component(e, Position { x: 0.0, y: 0.0 });
        world.add_component(e, Velocity { x: 1.0, y: 0.0 });
        let mask = world.entity_mask(e);
        assert!(mask.has(world.registry.id_of::<Position>().unwrap().raw()));
        assert!(mask.has(world.registry.id_of::<Velocity>().unwrap().raw()));
    }
}
