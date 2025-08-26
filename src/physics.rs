use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::Bounds;

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                steer,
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
#[require(Position, Rotation)]
pub struct Velocity(pub Vec2);

fn velocity(
    mut commands: Commands,
    time: Res<Time>,
    bounds: Res<Bounds>,
    positions: Query<(Entity, &Position, &Velocity)>,
) {
    for (entity, position, velocity) in positions.iter() {
        let mut position = position.0;
        position += velocity.0 * time.delta().as_secs_f32();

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

#[derive(Debug, Default, Component)]
pub struct Rotation(pub f32);

fn rotation(mut rotations: Query<(&mut Transform, &Rotation), Changed<Rotation>>) {
    for (mut transform, rotation) in rotations.iter_mut() {
        transform.rotation = Quat::from_rotation_z(rotation.0);
    }
}

#[derive(Debug, Default, Clone, Copy, Component)]
#[require(Velocity, SteerWeight)]
pub struct Steer(pub Vec2);

#[derive(Debug, Clone, Copy, Component)]
pub struct SteerWeight(pub f32);

impl Default for SteerWeight {
    fn default() -> Self {
        Self(0.025)
    }
}

fn steer(mut steers: Query<(&mut Velocity, &Steer, &SteerWeight)>) {
    for (mut velocity, steer, weight) in steers.iter_mut() {
        let steer = steer.0.normalize_or_zero();
        if steer != Vec2::ZERO {
            let new_vel = velocity.0.rotate_towards(steer, weight.0);
            if new_vel != steer && velocity.0 != new_vel {
                velocity.0 = new_vel;
            }
        }
    }
}
