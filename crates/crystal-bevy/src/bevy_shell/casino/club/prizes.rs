//! Every trade is rechecked when confirmed. Grant first, then debit exactly once.
//! A partner must join the team here, never be silently sent to a PC.
use crystal_assets::GameDataSet;
use crystal_core::models::Dv;
use crystal_core::state::GameState;
use crystal_core::systems::gift_pokemon::GiftPokemonRequest;

#[derive(Clone, Copy)]
pub(super) struct Partner {
    pub(super) name: &'static str,
    pub(super) level: u8,
    pub(super) nickname: &'static str,
    pub(super) cost: u16,
}

pub(super) const PARTNERS: [Partner; 6] = [
    Partner {
        name: "CRISPIP",
        level: 12,
        nickname: "POPCORN",
        cost: 65,
    },
    Partner {
        name: "LOOBIT",
        level: 14,
        nickname: "ECHO",
        cost: 95,
    },
    Partner {
        name: "CINDORE",
        level: 16,
        nickname: "RIVET",
        cost: 135,
    },
    Partner {
        name: "POUCHID",
        level: 18,
        nickname: "SATIN",
        cost: 175,
    },
    Partner {
        name: "TRILUME",
        level: 20,
        nickname: "MARQUEE",
        cost: 280,
    },
    Partner {
        name: "MOTHOSAIC",
        level: 22,
        nickname: "ENCORE",
        cost: 400,
    },
];

pub(super) const ITEMS: [(&str, &str, u16, u32); 3] = [
    ("MAX_REVIVE", "MAX REVIVE", 50, 2),
    ("LEFTOVERS", "LEFTOVERS", 300, 5),
    ("LUCKY_EGG", "LUCKY EGG", 550, 8),
];

pub(super) const COUNT: usize = PARTNERS.len() + ITEMS.len();

#[derive(Clone, Copy)]
pub(super) struct Prize {
    pub(super) name: &'static str,
    pub(super) cost: u16,
    pub(super) medals: u32,
    pub(super) taken: bool,
}

impl Prize {
    pub(super) fn at(index: usize, redeemed: u16) -> Self {
        if let Some(p) = PARTNERS.get(index) {
            Self {
                name: p.name,
                cost: p.cost,
                medals: index as u32 + 1,
                taken: redeemed & (1 << index) != 0,
            }
        } else {
            let (_, name, cost, medals) = ITEMS[index - PARTNERS.len()];
            Self {
                name,
                cost,
                medals,
                taken: false,
            }
        }
    }

    pub(super) fn eligible(self, medals: u16, coins: u16) -> Result<(), &'static str> {
        if self.taken {
            Err("ALREADY JOINED")
        } else if medals.count_ones() < self.medals {
            Err("EARN MORE MEDALS")
        } else if coins < self.cost {
            Err("NEED MORE COINS")
        } else {
            Ok(())
        }
    }
}

pub(super) fn trade(
    state: &mut GameState,
    data: &GameDataSet,
    index: usize,
) -> Result<&'static str, &'static str> {
    let prize = Prize::at(index, state.northstar.arcade.redeemed);
    prize.eligible(state.northstar.arcade.medals, state.coins)?;
    let message = if let Some(p) = PARTNERS.get(index) {
        if !state.storage.party.has_space() {
            return Err("PARTY FULL");
        }
        let request = GiftPokemonRequest {
            species_id: p.name.into(),
            level: p.level,
            held_item_id: None,
            nickname: Some(p.nickname.into()),
            original_trainer_name: state.player_name.clone(),
            original_trainer_id: state.player_id,
            caught_data: None,
            source_script: "MnMidwayPrizeDesk".into(),
            command_index: index,
            egg: false,
            // Each prize has its own fixed spread. Saving before the counter
            // neither rerolls the partner nor advances wild encounter draws.
            dvs: Dv::from_non_hp(15, 12, 10 + index as u8, 15),
        };
        let gift = data
            .grant_gift_pokemon_to_state(state, request)
            .map_err(|_| "UNAVAILABLE")?;
        if gift.location.is_none() {
            return Err("PARTY FULL");
        }
        state.northstar.arcade.redeemed |= 1 << index;
        "JOINED YOUR PARTY"
    } else {
        let id = ITEMS[index - PARTNERS.len()].0;
        let definition = data.item(id).map_err(|_| "UNAVAILABLE")?;
        if !state.bag.add_item(definition, 1).map_err(|_| "PACK FULL")? {
            return Err("PACK FULL");
        }
        "ITEM IN PACK"
    };
    state.coins -= prize.cost;
    Ok(message)
}
