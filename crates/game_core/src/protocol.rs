use serde::{Deserialize, Serialize};

use crate::combat::{BattleResult, CombatEvent, UnitPlacement};
use crate::economy::{PlayerState, UnitLocation};

/// Commands sent from a client to the authoritative 8-player PVP server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ClientCommand {
    JoinLobby { player_name: String },
    BuyShopSlot { slot_idx: usize },
    RefreshShop,
    BuyXp,
    MoveUnit { from: UnitLocation, to: UnitLocation },
    SellUnit { loc: UnitLocation },
    CraftItems { idx_a: usize, idx_b: usize },
    EquipItem { bag_idx: usize, loc: UnitLocation },
    ReadyForCombat,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LobbyPlayerSummary {
    pub player_id: u32,
    pub name: String,
    pub hp: i32,
    pub level: u8,
    pub gold: i32,
    pub alive: bool,
    pub is_bot: bool,
}

/// Authoritative messages sent from `game_server` to connected clients.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServerMessage {
    Welcome {
        player_id: u32,
        lobby: Vec<LobbyPlayerSummary>,
    },
    StateSync {
        player: Box<PlayerState>,
        lobby: Vec<LobbyPlayerSummary>,
    },
    ActionError {
        reason: String,
    },
    BattleResolved {
        round: u32,
        opponent_name: String,
        seed: u64,
        placements: Vec<UnitPlacement>,
        result: BattleResult,
        events: Vec<CombatEvent>,
    },
    MatchFinished {
        winner_name: String,
        standings: Vec<LobbyPlayerSummary>,
    },
}
