use bevy::prelude::*;

use crate::physics::{MaxVelocity, MinVelocity, Velocity};
use crate::{HEIGHT, WIDTH};

use rule::{AlignmentVector, CohesionVector, SeperationVector, TargetVector};

mod debug;
mod rule;

const COUNT: usize = 100;

const BOID_RADIUS: f32 = 10.0;
const BOID_COLOR: Color = Color::WHITE;

const MAX_SPEED: f32 = 150.0;
const MIN_SPEED: f32 = 80.0;
const MAX_STEER_FORCE: f32 = 50.0;

pub struct BoidPlugin;

impl Plugin for BoidPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_boids)
            .add_plugins((debug::DebugPlugin, rule::RulePlugin));
    }
}

fn spawn_boids(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mut triangle = Triangle2d::default();
    triangle.vertices.iter_mut().for_each(|v| *v *= BOID_RADIUS);
    let mesh = meshes.add(triangle);
    let material = materials.add(ColorMaterial::from_color(BOID_COLOR));

    for _ in 0..COUNT {
        commands.spawn((
            Boid,
            MinVelocity(MIN_SPEED),
            MaxVelocity(MAX_SPEED),
            Velocity(
                MAX_SPEED
                    * Vec2::new(
                        rand::random_range(-WIDTH / 2.0..WIDTH / 2.0),
                        rand::random_range(-HEIGHT / 2.0..HEIGHT / 2.0),
                    )
                    .normalize_or(Vec2::X * MAX_SPEED),
            ),
            Transform::from_translation(Vec3::new(
                rand::random_range(-WIDTH / 2.0..WIDTH / 2.0),
                rand::random_range(-HEIGHT / 2.0..HEIGHT / 2.0),
                0.0,
            )),
            Mesh2d(mesh.clone()),
            MeshMaterial2d(material.clone()),
        ));
    }
}

#[derive(Debug, Component)]
#[require(SeperationVector, AlignmentVector, CohesionVector, TargetVector)]
pub struct Boid;
