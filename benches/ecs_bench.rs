use criterion::{black_box, criterion_group, criterion_main, Criterion};

use pythone_ecs::*;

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

fn bench_spawn_100k(c: &mut Criterion) {
    c.bench_function("spawn_100k_entities", |b| {
        b.iter(|| {
            let mut world = World::new();
            for _ in 0..100_000 {
                black_box(world.spawn());
            }
        });
    });
}

fn bench_spawn_add_component_10k(c: &mut Criterion) {
    c.bench_function("spawn_10k_add_position_velocity", |b| {
        b.iter(|| {
            let mut world = World::new();
            for _ in 0..10_000 {
                let e = world.spawn();
                world.add_component(e, Position { x: 1.0, y: 2.0 });
                world.add_component(e, Velocity { x: 0.5, y: -0.5 });
            }
        });
    });
}

fn bench_query_all_10k(c: &mut Criterion) {
    let mut world = World::new();
    for _ in 0..10_000 {
        let e = world.spawn();
        world.add_component(e, Position { x: 1.0, y: 2.0 });
        world.add_component(e, Velocity { x: 0.5, y: -0.5 });
    }

    c.bench_function("query_10k_position_velocity", |b| {
        b.iter(|| {
            let q = QueryTwo::<Position, Velocity>::new(&world).unwrap();
            for (_e, pos, vel) in q.iter() {
                black_box(pos.x + vel.x);
            }
        });
    });
}

criterion_group!(benches, bench_spawn_100k, bench_spawn_add_component_10k, bench_query_all_10k);
criterion_main!(benches);
