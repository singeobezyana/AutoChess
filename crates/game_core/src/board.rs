use std::collections::{BTreeMap, BTreeSet};

use hexx::Hex;
use pathfinding::prelude::astar;
use serde::{Deserialize, Serialize};

/// Board dimensions: 7 columns x 6 rows (rows 0..3 enemy half, rows 3..6 player half).
pub const BOARD_COLS: i32 = 7;
pub const BOARD_ROWS: i32 = 6;
pub const PLAYER_START_ROW: i32 = 3;

/// Convert offset `(col, row)` (odd-r pointy-top layout) to axial `hexx::Hex`.
pub fn offset_to_hex(col: i32, row: i32) -> Hex {
    let q = col - (row - (row & 1)) / 2;
    let r = row;
    Hex::new(q, r)
}

/// Convert axial `hexx::Hex` back to offset `(col, row)` (odd-r pointy-top layout).
pub fn hex_to_offset(hex: Hex) -> (i32, i32) {
    let col = hex.x + (hex.y - (hex.y & 1)) / 2;
    let row = hex.y;
    (col, row)
}

#[inline]
fn hex_key(hex: Hex) -> (i32, i32) {
    (hex.x, hex.y)
}

/// Returns true if `hex` lies within the valid 7x6 hex board.
pub fn is_valid_board_hex(hex: Hex) -> bool {
    let (c, r) = hex_to_offset(hex);
    (0..BOARD_COLS).contains(&c) && (0..BOARD_ROWS).contains(&r)
}

/// Returns true if `hex` is in the player's deployment half (rows 3..6).
pub fn is_player_deploy_hex(hex: Hex) -> bool {
    let (c, r) = hex_to_offset(hex);
    (0..BOARD_COLS).contains(&c) && (PLAYER_START_ROW..BOARD_ROWS).contains(&r)
}

/// All valid hexes on the 7x6 board in deterministic row-major order.
pub fn all_board_hexes() -> Vec<Hex> {
    let mut out = Vec::with_capacity((BOARD_COLS * BOARD_ROWS) as usize);
    for r in 0..BOARD_ROWS {
        for c in 0..BOARD_COLS {
            out.push(offset_to_hex(c, r));
        }
    }
    out
}

/// Mirror a player hex `(col, row)` to the enemy side for PVP matchups.
pub fn mirror_hex_for_enemy(hex: Hex) -> Hex {
    let (c, r) = hex_to_offset(hex);
    let mirrored_c = (BOARD_COLS - 1) - c;
    let mirrored_r = (BOARD_ROWS - 1) - r;
    offset_to_hex(mirrored_c, mirrored_r)
}

/// Deterministic hex occupancy & A* pathfinder (keyed by `(q, r)` for strict `Ord` determinism).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HexBoard {
    /// Occupied hexes `(q, r)` -> unit runtime ID.
    pub occupied: BTreeMap<(i32, i32), u32>,
    /// Reserved target hexes `(q, r)` (while a unit is stepping into it) -> unit runtime ID.
    pub reserved: BTreeMap<(i32, i32), u32>,
}

impl HexBoard {
    pub fn is_blocked_for(&self, hex: Hex, unit_id: u32) -> bool {
        if !is_valid_board_hex(hex) {
            return true;
        }
        let k = hex_key(hex);
        if let Some(&occ) = self.occupied.get(&k) {
            if occ != unit_id {
                return true;
            }
        }
        if let Some(&res) = self.reserved.get(&k) {
            if res != unit_id {
                return true;
            }
        }
        false
    }

    pub fn place(&mut self, hex: Hex, unit_id: u32) {
        self.occupied.insert(hex_key(hex), unit_id);
    }

    pub fn remove(&mut self, hex: Hex, unit_id: u32) {
        let k = hex_key(hex);
        if self.occupied.get(&k) == Some(&unit_id) {
            self.occupied.remove(&k);
        }
        if self.reserved.get(&k) == Some(&unit_id) {
            self.reserved.remove(&k);
        }
    }

    pub fn reserve(&mut self, hex: Hex, unit_id: u32) {
        self.reserved.insert(hex_key(hex), unit_id);
    }

    pub fn release_reservation(&mut self, unit_id: u32) {
        self.reserved.retain(|_, &mut v| v != unit_id);
    }

    /// Deterministic A* pathfinding on the hex grid toward any hex within `attack_range` of `target_hex`.
    /// Returns the next immediate step `Hex` if a path exists.
    pub fn find_next_step_toward(
        &self,
        unit_id: u32,
        start: Hex,
        target_hex: Hex,
        attack_range: u32,
    ) -> Option<Hex> {
        if start.unsigned_distance_to(target_hex) <= attack_range {
            return None;
        }

        let mut blocked = BTreeSet::new();
        for (&k, &id) in &self.occupied {
            if id != unit_id {
                blocked.insert(k);
            }
        }
        for (&k, &id) in &self.reserved {
            if id != unit_id {
                blocked.insert(k);
            }
        }

        let result = astar(
            &start,
            |&curr| {
                let mut neighbors = Vec::with_capacity(6);
                for n in curr.all_neighbors() {
                    if is_valid_board_hex(n) && !blocked.contains(&hex_key(n)) {
                        neighbors.push((n, 1u32));
                    }
                }
                neighbors
            },
            |&curr| curr.unsigned_distance_to(target_hex),
            |&curr| curr.unsigned_distance_to(target_hex) <= attack_range,
        );

        if let Some((path, _cost)) = result {
            if path.len() >= 2 {
                return Some(path[1]);
            }
        }

        let mut best: Option<(u32, Hex)> = None;
        let curr_dist = start.unsigned_distance_to(target_hex);
        for n in start.all_neighbors() {
            if is_valid_board_hex(n) && !blocked.contains(&hex_key(n)) {
                let d = n.unsigned_distance_to(target_hex);
                if d < curr_dist {
                    match best {
                        None => best = Some((d, n)),
                        Some((bd, _)) if d < bd => best = Some((d, n)),
                        _ => {}
                    }
                }
            }
        }
        best.map(|(_, h)| h)
    }
}
