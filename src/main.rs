use bevy::prelude::*;
use bevy::window::WindowResolution;

mod boid;
mod physics;
mod spatial;

pub const WIDTH: f32 = 500.0;
pub const HEIGHT: f32 = 500.0;

fn main() {
    App::default()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    resolution: WindowResolution::new(WIDTH * 2.0, HEIGHT),
                    ..Default::default()
                }),
                ..Default::default()
            }),
            bevy_egui::EguiPlugin::default(),
            bevy_inspector_egui::quick::WorldInspectorPlugin::default(),
        ))
        .add_plugins((
            boid::BoidPlugin,
            physics::PhysicsPlugin,
            spatial::SpatialPlugin,
        ))
        .insert_resource(Bounds(Rect::from_center_size(
            Vec2::ZERO,
            Vec2::new(WIDTH, HEIGHT),
        )))
        .add_systems(Startup, camera)
        .add_systems(Update, close_on_escape)
        .run();
}

fn camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn close_on_escape(mut writer: EventWriter<AppExit>, input: Res<ButtonInput<KeyCode>>) {
    if input.just_pressed(KeyCode::Escape) {
        writer.write(AppExit::Success);
    }
}

#[derive(Debug, Resource)]
pub struct Bounds(pub Rect);
