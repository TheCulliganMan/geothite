//! Static collision and actor checks for the Brainerd shore.

use anyhow::{Context, Result};
use crystal_core::world::collision::{TilesetCollision, sample_collision};
use crystal_core::world::map::{OverworldMapData, TilePosition};
use crystal_core::world::movement::OccupiedTile;

use crate::{CompiledGamePack, MapModule};

pub(crate) struct Surface {
    map: OverworldMapData,
    collision: TilesetCollision,
    bodies: Vec<OccupiedTile>,
}

impl Surface {
    pub fn occupied(&self, at: [u16; 2]) -> Result<bool> {
        let at = tile(at)?;
        Ok(self.bodies.iter().any(|body| body.tile == at))
    }
    pub fn new(pack: &CompiledGamePack, room: &MapModule) -> Result<Self> {
        Ok(Self {
            map: OverworldMapData::from_attributes(&room.id, &room.attributes, room.blocks.clone()),
            collision: pack.data.tileset_collision(&room.attributes.tileset_name)?,
            bodies: room
                .objects
                .iter()
                .map(|actor| {
                    Ok(OccupiedTile {
                        tile: tile([actor.x, actor.y])?,
                        object_identifier: actor.object_identifier.clone(),
                    })
                })
                .collect::<Result<_>>()?,
        })
    }

    pub fn permission(&self, at: [u16; 2]) -> Result<u8> {
        Ok(sample_collision(&self.map, &self.collision, tile(at)?)
            .context("Gym tile outside authored bounds")?
            .permission)
    }
}

fn tile([x, y]: [u16; 2]) -> Result<TilePosition> {
    Ok(TilePosition::new(i16::try_from(x)?, i16::try_from(y)?))
}
