use bevy::platform::collections::HashMap;
use bevy::prelude::*;

use crate::Bounds;
use crate::boid::Boid;
use crate::physics::{Position, Velocity};

pub struct SpatialPlugin;

impl Plugin for SpatialPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SpatialMap::new(UVec2::ONE * 3))
            .add_systems(PreUpdate, spatial_map);
    }
}

#[derive(Debug, Resource)]
pub struct SpatialMap {
    cells: UVec2,
    map: HashMap<SpatialBin, Vec<SpatialData>>,
    bounds: Rect,
}

impl SpatialMap {
    pub fn new(cells: UVec2) -> Self {
        debug_assert!(cells.x > 0);
        debug_assert!(cells.y > 0);

        Self {
            cells,
            map: HashMap::default(),
            bounds: Rect::default(),
        }
    }

    pub fn cells(&self) -> UVec2 {
        self.cells
    }

    pub fn bounds(&self) -> Rect {
        self.bounds
    }

    pub fn neighbors(&self, bin: SpatialBin) -> impl Iterator<Item = SpatialData> {
        let neighbors = [
            IVec2::ZERO,
            IVec2::X,
            IVec2::Y,
            IVec2::NEG_X,
            IVec2::NEG_Y,
            IVec2::NEG_ONE,
            IVec2::ONE,
            IVec2::new(1, -1),
            IVec2::new(-1, 1),
        ]
        .map(|neighbor| SpatialBin(neighbor + bin.0));

        neighbors
            .into_iter()
            .flat_map(|bin| self.map.get(&bin).map(|data| data.iter().copied()))
            .flatten()
    }

    pub fn iter(&self) -> impl Iterator<Item = (SpatialBin, &[SpatialData])> {
        self.map.iter().map(|(bin, data)| (*bin, data.as_slice()))
    }

    pub fn clear(&mut self) {
        self.map.clear();
    }
}

fn spatial_map(
    mut spatial: ResMut<SpatialMap>,
    bounds: Res<Bounds>,
    boids: Query<(Entity, &Position, &Velocity), With<Boid>>,
) {
    if bounds.is_changed() || bounds.is_added() {
        spatial.bounds = bounds.0;
    }
    spatial.clear();
    for (entity, position, velocity) in &boids {
        let bin = SpatialBin::from_position(spatial.bounds, spatial.cells, *position);
        spatial.map.entry(bin).or_default().push(SpatialData {
            entity,
            position: *position,
            velocity: *velocity,
        });
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpatialBin(IVec2);

impl SpatialBin {
    pub fn from_position(bounds: Rect, cells: UVec2, position: Position) -> Self {
        debug_assert!(bounds.contains(position.0));
        SpatialBin(
            ((position.0 - bounds.min) / Vec2::new(bounds.width(), bounds.height())
                * cells.as_vec2())
            .floor()
            .as_ivec2(),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpatialData {
    pub entity: Entity,
    pub position: Position,
    pub velocity: Velocity,
}

#[cfg(test)]
mod test {
    use super::*;

    fn data(position: usize) -> SpatialData {
        SpatialData {
            entity: Entity::PLACEHOLDER,
            position: Position(Vec2::new(position as f32, position as f32)),
            velocity: Velocity::default(),
        }
    }

    fn bin(x: i32, y: i32) -> SpatialBin {
        SpatialBin(IVec2::new(x, y))
    }

    #[test]
    fn simple() {
        let mut spatial = SpatialMap::new(UVec2::splat(1));
        spatial.map.insert(bin(0, 0), vec![data(0)]);
        spatial.map.insert(bin(1, 1), vec![data(1)]);
        spatial.map.insert(bin(1, 2), vec![data(2)]);
        spatial.map.insert(bin(-2, 0), vec![data(3)]);

        assert_eq!(
            spatial.neighbors(bin(0, 0)).collect::<Vec<_>>(),
            vec![data(0), data(1)],
        );

        spatial.clear();

        spatial.map.insert(bin(0, 0), vec![data(0)]);
        spatial.map.insert(bin(-1, 0), vec![data(1)]);
        spatial.map.insert(bin(1, 1), vec![data(2), data(3)]);

        assert_eq!(
            spatial.neighbors(bin(0, 0)).collect::<Vec<_>>(),
            vec![data(0), data(1), data(2), data(3)],
        );
    }
}
