use bevy::color::palettes::css::{BLUE, GRAY, GREEN, RED, YELLOW};
use bevy::input::common_conditions::input_toggle_active;
use bevy::prelude::*;

use crate::physics::Position;
use crate::spatial::SpatialMap;

use super::Boid;
use super::rule::{
    AlignmentVector, CohesionVector, SeperationRadius, SeperationVector, ViewAngle, ViewRadius,
};

const GRID_COLOR: Color = Color::Srgba(GRAY);
const TARGET_COLOR: Color = Color::Srgba(RED);
const NEIGHBOR_COLOR: Color = Color::Srgba(GREEN);
const BAD_NEIGHBOR_COLOR: Color = Color::Srgba(RED);

const SEPERATION_COLOR: Color = Color::Srgba(RED);
const ALIGNMENT_COLOR: Color = Color::Srgba(BLUE);
const COHESION_COLOR: Color = Color::Srgba(YELLOW);

const VECTOR_SCALE: f32 = 25.0;

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(target)
            .add_observer(highlight_target)
            .add_systems(
                Update,
                (cells, neighbors, seperation, alignment, cohesion)
                    .run_if(input_toggle_active(false, KeyCode::KeyD)),
            );
    }
}

#[derive(Debug, Component)]
pub struct Target;

fn target(
    trigger: Trigger<OnAdd, Boid>,
    mut commands: Commands,
    targeted: Option<Single<&Target>>,
) {
    if targeted.is_none() {
        commands.entity(trigger.target()).insert(Target);
    }
}

fn highlight_target(
    trigger: Trigger<OnInsert, Target>,
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.entity(trigger.target()).insert(MeshMaterial2d(
        materials.add(ColorMaterial::from_color(TARGET_COLOR)),
    ));
}

fn cells(mut gizmos: Gizmos, spatial: Res<SpatialMap>) {
    let cells = spatial.cells();
    let bounds = spatial.bounds();
    gizmos.grid_2d(
        Isometry2d::from_translation(bounds.center()),
        cells,
        bounds.size() / cells.as_vec2(),
        GRID_COLOR,
    );
}

fn neighbors(
    mut gizmos: Gizmos,
    spatial: Res<SpatialMap>,
    target_entity: Single<Entity, With<Target>>,
    view_radius: Res<ViewRadius>,
    seperation_radius: Res<SeperationRadius>,
    view_angle: Res<ViewAngle>,
) -> Result {
    for (bin, data) in spatial.iter() {
        for &target in data.iter() {
            if target.entity != *target_entity {
                continue;
            }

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
                let dist = data.position.0.distance(target.position.0);
                if dist <= seperation_radius.0 {
                    gizmos.line_2d(target.position.0, data.position.0, BAD_NEIGHBOR_COLOR);
                } else {
                    gizmos.line_2d(target.position.0, data.position.0, NEIGHBOR_COLOR);
                }
            }

            return Ok(());
        }
    }

    Ok(())
}

fn seperation(mut gizmos: Gizmos, target: Single<(&Position, &SeperationVector), With<Target>>) {
    let (position, vector) = target.into_inner();
    gizmos.arrow_2d(
        position.0,
        position.0 + vector.0 * VECTOR_SCALE,
        SEPERATION_COLOR,
    );
}

fn alignment(mut gizmos: Gizmos, target: Single<(&Position, &AlignmentVector), With<Target>>) {
    let (position, vector) = target.into_inner();
    gizmos.arrow_2d(
        position.0,
        position.0 + vector.0 * VECTOR_SCALE,
        ALIGNMENT_COLOR,
    );
}

fn cohesion(mut gizmos: Gizmos, target: Single<(&Position, &CohesionVector), With<Target>>) {
    let (position, vector) = target.into_inner();
    gizmos.arrow_2d(
        position.0,
        position.0 + vector.0 * VECTOR_SCALE,
        COHESION_COLOR,
    );
}
