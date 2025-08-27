use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::Bounds;

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                acceleration,
                velocity,
                (position, (velocity_rotate, rotation).chain()),
            )
                .chain()
                .in_set(PhysicsSet),
        )
        .add_observer(insert_position);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, SystemSet)]
pub struct PhysicsSet;

#[derive(Debug, Default, Clone, Copy, PartialEq, Component)]
#[require(Transform)]
#[component(immutable)]
pub struct Position(pub Vec2);

fn insert_position(
    trigger: Trigger<OnAdd, Position>,
    mut commands: Commands,
    transforms: Query<&Transform>,
) -> Result {
    let transform = transforms.get(trigger.target())?;
    commands
        .entity(trigger.target())
        .insert(Position(transform.translation.xy()));
    Ok(())
}

fn position(mut positions: Query<(&mut Transform, &Position), Changed<Position>>) {
    for (mut transform, position) in positions.iter_mut() {
        transform.translation = position.0.extend(transform.translation.z);
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Component)]
#[require(MinVelocity, MaxVelocity, Acceleration, Position, Rotation)]
pub struct Velocity(pub Vec2);

#[derive(Debug, Default, Clone, Copy, Component)]
pub struct MinVelocity(pub f32);

#[derive(Debug, Default, Clone, Copy, Component)]
pub struct MaxVelocity(pub f32);

fn velocity(
    mut commands: Commands,
    time: Res<Time>,
    bounds: Res<Bounds>,
    positions: Query<(Entity, &Position, &Velocity, &MinVelocity, &MaxVelocity)>,
) {
    for (entity, position, velocity, min, max) in positions.iter() {
        let mut position = position.0;
        let dir = velocity.0.normalize_or_zero();
        let len = velocity.0.length().clamp(min.0, max.0);
        position += dir * len * time.delta().as_secs_f32();

        if position.x > bounds.0.max.x {
            position.x = bounds.0.min.x;
        } else if position.x < bounds.0.min.x {
            position.x = bounds.0.max.x;
        }

        if position.y > bounds.0.max.y {
            position.y = bounds.0.min.y;
        } else if position.y < bounds.0.min.y {
            position.y = bounds.0.max.y;
        }

        commands.entity(entity).insert(Position(position));
    }
}

fn velocity_rotate(
    mut rotations: Query<(&mut Rotation, &Velocity), Or<(Changed<Velocity>, Changed<Rotation>)>>,
) {
    for (mut rotation, velocity) in rotations.iter_mut() {
        if velocity.0 != Vec2::ZERO {
            rotation.0 = velocity.0.to_angle() - FRAC_PI_2;
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Component)]
pub struct Acceleration(pub Vec2);

fn acceleration(time: Res<Time>, mut velocities: Query<(&Acceleration, &mut Velocity)>) {
    for (acceleration, mut velocity) in velocities.iter_mut() {
        velocity.0 += acceleration.0 * time.delta().as_secs_f32();
    }
}

#[derive(Debug, Default, Component)]
pub struct Rotation(pub f32);

fn rotation(mut rotations: Query<(&mut Transform, &Rotation), Changed<Rotation>>) {
    for (mut transform, rotation) in rotations.iter_mut() {
        transform.rotation = Quat::from_rotation_z(rotation.0);
    }
}
