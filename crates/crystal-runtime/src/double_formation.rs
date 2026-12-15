//! Fixed screen positions for the four battlers, independent of command order.

use crystal_core::battle::doubles::DoubleTarget;
use crystal_core::models::{Dv, Pokemon};

use crate::{RuntimeBattleSnapshot, RuntimePartySnapshot};

/// Current picture for a battler, including visual effects that do not
/// change the underlying party species.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeDoublePicture<'a> {
    /// Fainted or currently out of sight.
    Hidden,
    /// Protected by a substitute.
    Substitute,
    /// Normal or transformed species and its palette determinants.
    Pokemon { species: &'a str, dvs: Dv },
}

impl RuntimeBattleSnapshot {
    /// Returns opponents left to right, then allies left to right. Empty
    /// positions stay empty when a side has run out of reserves.
    pub fn double_formation<'a>(
        &'a self,
        party: &'a RuntimePartySnapshot,
    ) -> [Option<&'a Pokemon>; 4] {
        let player = |index| {
            party
                .slots
                .iter()
                .find(|slot| Some(slot.index) == index)
                .map(|slot| &slot.pokemon)
        };
        let mut allies = [
            player(self.active_player_party_index),
            player(self.player_partner_index),
        ];
        if self.choosing_partner {
            allies.swap(0, 1);
        }
        [
            Some(&self.enemy_pokemon),
            self.enemy_partner_index
                .and_then(|i| self.enemy_party.get(i)),
            allies[0],
            allies[1],
        ]
    }

    /// Index of the player issuing a command in [Self::double_formation].
    pub fn double_actor_position(&self) -> usize {
        2 + usize::from(self.choosing_partner)
    }

    /// Index of the highlighted recipient in [Self::double_formation].
    pub fn double_target_position(&self) -> Option<usize> {
        match self.double_target? {
            DoubleTarget::Opponent => Some(0),
            DoubleTarget::OtherOpponent => Some(1),
            DoubleTarget::Partner => Some(2 + usize::from(!self.choosing_partner)),
            DoubleTarget::Automatic => None,
        }
    }

    /// Selects the picture for an occupied position in [Self::double_formation].
    pub fn double_picture<'a>(
        &'a self,
        position: usize,
        mon: &'a Pokemon,
    ) -> RuntimeDoublePicture<'a> {
        let (transform, substitute, hidden) = if position == self.double_actor_position() {
            (
                self.player_transformed_species
                    .as_deref()
                    .zip(self.player_transformed_dvs),
                self.player_substitute_hp,
                self.player_semi_invulnerable,
            )
        } else if position == 0 {
            (
                self.enemy_transformed_species
                    .as_deref()
                    .zip(self.enemy_transformed_dvs),
                self.enemy_substitute_hp,
                self.enemy_semi_invulnerable,
            )
        } else {
            let (index, appearance) = if position == 1 {
                (
                    self.enemy_partner_index,
                    self.enemy_partner_appearance.as_ref(),
                )
            } else {
                (
                    self.player_partner_index,
                    self.player_partner_appearance.as_ref(),
                )
            };
            // A retained pre-switch scene can show an earlier occupant.
            if let Some(form) = appearance.filter(|form| Some(form.party_index) == index) {
                (
                    form.transform
                        .as_ref()
                        .map(|(name, dvs)| (name.as_str(), *dvs)),
                    form.substitute_hp,
                    form.semi_invulnerable,
                )
            } else {
                (None, 0, false)
            }
        };
        if (mon.hp == 0
            && !self
                .double_faint_pending
                .get(position)
                .copied()
                .unwrap_or(false))
            || hidden
        {
            return RuntimeDoublePicture::Hidden;
        }
        if substitute > 0 {
            return RuntimeDoublePicture::Substitute;
        }
        let (species, dvs) = transform.unwrap_or((&mon.species.id, mon.dvs));
        RuntimeDoublePicture::Pokemon { species, dvs }
    }
}
