use bevy::prelude::*;

use crate::boid::MAX_STEER_FORCE;
use crate::physics::{Acceleration, PhysicsSet, Velocity};
use crate::spatial::SpatialMap;

use super::Boid;

pub struct RulePlugin;

impl Plugin for RulePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ViewRadius>()
            .init_resource::<ViewAngle>()
            .init_resource::<SeperationRadius>()
            .init_resource::<SeperationWeight>()
            .init_resource::<AlignmentWeight>()
            .init_resource::<CohesionWeight>()
            .init_resource::<TargetWeight>()
            .add_systems(
                Update,
                (
                    (toggle_target, target, vectors, apply_vectors)
                        .chain()
                        .in_set(RuleSet)
                        .before(PhysicsSet),
                    clear_acceleration.after(PhysicsSet),
                ),
            )
            .register_type::<ViewRadius>()
            .register_type::<ViewAngle>()
            .register_type::<SeperationWeight>()
            .register_type::<AlignmentWeight>()
            .register_type::<CohesionWeight>()
            .register_type::<TargetWeight>();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, SystemSet)]
pub struct RuleSet;

#[derive(Debug, Component)]
#[require(Transform)]
pub struct Target;

fn toggle_target(
    mut commands: Commands,
    input: Res<ButtonInput<KeyCode>>,
    target: Option<Single<Entity, With<Target>>>,
) {
    if input.just_pressed(KeyCode::KeyT) {
        if let Some(target) = target {
            commands.entity(*target).despawn();
        } else {
            commands.spawn(Target);
        }
    }
}

fn target(
    window: Single<&Window>,
    camera_q: Single<(&Camera, &GlobalTransform)>,
    mut target: Single<&mut Transform, With<Target>>,
) {
    let (camera, camera_transform) = camera_q.into_inner();

    if let Some(world_position) = window
        .cursor_position()
        .and_then(|cursor| camera.viewport_to_world_2d(camera_transform, cursor).ok())
    {
        target.translation.x = world_position.x;
        target.translation.y = world_position.y;
    }
}

#[derive(Debug, Resource, Reflect)]
#[reflect(Resource)]
pub struct ViewRadius(pub f32);

impl Default for ViewRadius {
    fn default() -> Self {
        Self(100.0)
    }
}

#[derive(Debug, Resource, Reflect)]
#[reflect(Resource)]
pub struct SeperationRadius(pub f32);

impl Default for SeperationRadius {
    fn default() -> Self {
        Self(50.0)
    }
}

#[derive(Debug, Resource, Reflect)]
#[reflect(Resource)]
pub struct ViewAngle(pub f32);

impl Default for ViewAngle {
    fn default() -> Self {
        Self(std::f32::consts::PI / 1.5)
    }
}

macro_rules! rule {
    {
        $(#[$attr:meta])* $ident:ident $default:literal
    } => {
        $(#[$attr])*
        pub struct $ident(pub f32);

        impl Default for $ident {
            fn default() -> Self {
                Self($default)
            }
        }
    };
}

rule! {
    #[derive(Debug, Resource, Reflect)]
    #[reflect(Resource)]
    SeperationWeight 1.3
}

#[derive(Debug, Default, Component)]
pub struct SeperationVector(pub Vec2);

rule! {
    #[derive(Debug, Resource, Reflect)]
    #[reflect(Resource)]
    AlignmentWeight 1.2
}

#[derive(Debug, Default, Component)]
pub struct AlignmentVector(pub Vec2);

rule! {
    #[derive(Debug, Resource, Reflect)]
    #[reflect(Resource)]
    CohesionWeight 1.0
}

#[derive(Debug, Default, Component)]
pub struct CohesionVector(pub Vec2);

rule! {
    #[derive(Debug, Resource, Reflect)]
    #[reflect(Resource)]
    TargetWeight 1.0
}

#[derive(Debug, Default, Component)]
pub struct TargetVector(pub Vec2);

fn vectors(
    spatial: Res<SpatialMap>,
    mut boids: Query<
        (
            &mut SeperationVector,
            &mut AlignmentVector,
            &mut CohesionVector,
            &mut TargetVector,
        ),
        With<Boid>,
    >,
    view_radius: Res<ViewRadius>,
    seperation_radius: Res<SeperationRadius>,
    view_angle: Res<ViewAngle>,
    boid_target: Option<Single<&GlobalTransform, With<Target>>>,
) -> Result {
    let boid_target = boid_target.map(|t| t.translation().xy());

    for (bin, data) in spatial.iter() {
        for &target in data.iter() {
            let mut seperation_accum = Vec2::ZERO;
            let mut alignment_accum = Vec2::ZERO;
            let mut cohesion_accum = Vec2::ZERO;

            let mut count = 0;
            for data in spatial
                .neighbors(bin)
                .filter(|data| data.entity != target.entity)
                .filter(|data| {
                    target
                        .velocity
                        .0
                        .angle_to(data.position.0 - target.position.0)
                        .abs()
                        <= view_angle.0
                })
                .filter(|data| data.position.0.distance(target.position.0) <= view_radius.0)
            {
                count += 1;

                alignment_accum += data.velocity.0;
                cohesion_accum += data.position.0;

                let dist = data.position.0.distance(target.position.0);
                if dist <= seperation_radius.0 {
                    seperation_accum += (target.position.0 - data.position.0) / dist;
                }
            }

            let (mut seperation, mut alignment, mut cohesion, mut target_vector) =
                boids.get_mut(target.entity)?;
            alignment.0 = Vec2::ZERO;
            cohesion.0 = Vec2::ZERO;
            target_vector.0 = Vec2::ZERO;

            seperation.0 = seperation_accum.normalize_or_zero();
            if count > 0 {
                alignment.0 = (alignment_accum / count as f32).normalize_or_zero();
                cohesion.0 =
                    (cohesion_accum / count as f32 - target.position.0).normalize_or_zero();
            }

            if let Some(boid_target) = boid_target {
                target_vector.0 = (boid_target - target.position.0).normalize_or_zero();
            }
        }
    }

    Ok(())
}

fn apply_vectors(
    seperation: Res<SeperationWeight>,
    alignment: Res<AlignmentWeight>,
    cohesion: Res<CohesionWeight>,
    target: Res<TargetWeight>,
    mut boids: Query<
        (
            &mut Acceleration,
            &Velocity,
            &SeperationVector,
            &AlignmentVector,
            &CohesionVector,
            &TargetVector,
        ),
        With<Boid>,
    >,
) {
    for (mut acceleration, vel, sep, align, coh, tar) in boids.iter_mut() {
        acceleration.0 += steer(sep.0, *vel) * seperation.0;
        acceleration.0 += steer(align.0, *vel) * alignment.0;
        acceleration.0 += steer(coh.0, *vel) * cohesion.0;
        acceleration.0 += steer(tar.0, *vel) * target.0;
    }
}

fn steer(target: Vec2, velocity: Velocity) -> Vec2 {
    if target != Vec2::ZERO {
        debug_assert!(target.is_normalized());
        (target * MAX_STEER_FORCE - velocity.0).clamp_length_max(MAX_STEER_FORCE)
    } else {
        Vec2::ZERO
    }
}

fn clear_acceleration(mut acceleration: Query<&mut Acceleration, With<Boid>>) {
    for mut acceleration in acceleration.iter_mut() {
        acceleration.0 = Vec2::ZERO;
    }
}
