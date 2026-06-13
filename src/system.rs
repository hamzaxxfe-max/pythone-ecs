use crate::world::World;

pub trait System: Send + Sync {
    fn run(&self, world: &World);
    fn name(&self) -> &'static str;
}

pub trait SystemMut: Send + Sync {
    fn run(&mut self, world: &mut World);
    fn name(&self) -> &'static str;
}
