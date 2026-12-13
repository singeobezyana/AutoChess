use std::sync::Arc;

use game_core::board::mirror_hex_for_enemy;
use game_core::combat::{BattleResult, BattleSimulation, CombatEvent, Team, UnitPlacement};
use game_core::config::GameConfig;
use game_core::economy::{PlayerState, RoundOutcome, UnitLocation};
use game_core::items::ItemId;
use game_core::protocol::{ClientCommand, LobbyPlayerSummary, ServerMessage};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Mutex;

const LOBBY_SIZE: usize = 8;

struct PlayerSlot {
    state: PlayerState,
    is_bot: bool,
}

struct BattleReport {
    player_id: u32,
    opponent_name: String,
    seed: u64,
    placements: Vec<UnitPlacement>,
    result: BattleResult,
    event_count: usize,
    events: Vec<CombatEvent>,
}

struct MatchRoom {
    config: Arc<GameConfig>,
    rng: ChaCha8Rng,
    round: u32,
    players: Vec<PlayerSlot>,
}

impl MatchRoom {
    fn new(config: Arc<GameConfig>, seed: u64, mut human_name: Option<String>) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let bot_names = [
            "金甲战神",
            "青木长老",
            "玄水冰皇",
            "赤焰魔君",
            "厚土泰坦",
            "天雷法尊",
            "混沌行者",
            "无极剑圣",
        ];

        let mut players = Vec::with_capacity(LOBBY_SIZE);
        for (i, &bot_name) in bot_names.iter().enumerate() {
            let (name, is_bot) = if i == 0 {
                if let Some(h) = human_name.take() {
                    (h, false)
                } else {
                    (bot_name.to_string(), true)
                }
            } else {
                (bot_name.to_string(), true)
            };

            let mut ps = PlayerState::new((i + 1) as u32, name);
            ps.roll_shop(&config, &mut rng);
            players.push(PlayerSlot { state: ps, is_bot });
        }

        Self {
            config,
            rng,
            round: 1,
            players,
        }
    }

    fn lobby_summary(&self) -> Vec<LobbyPlayerSummary> {
        self.players
            .iter()
            .map(|p| LobbyPlayerSummary {
                player_id: p.state.player_id,
                name: p.state.name.clone(),
                hp: p.state.hp,
                level: p.state.level,
                gold: p.state.gold,
                alive: p.state.is_alive(),
                is_bot: p.is_bot,
            })
            .collect()
    }

    fn state_sync_for_human(&self) -> ServerMessage {
        ServerMessage::StateSync {
            player: Box::new(self.players[0].state.clone()),
            lobby: self.lobby_summary(),
        }
    }

    fn run_bot_prep_turns(&mut self) {
        for slot in &mut self.players {
            if !slot.is_bot || !slot.state.is_alive() {
                continue;
            }
            bot_take_prep_turn(&mut slot.state, &mut self.rng);
        }
    }

    /// Authoritatively pair all alive players into parallel battles, run `game_core::BattleSimulation`,
    /// apply HP damage & round economy, and return per-player battle reports (each in its own perspective).
    fn resolve_round(&mut self) -> Vec<BattleReport> {
        self.run_bot_prep_turns();

        let mut alive_indices: Vec<usize> = self
            .players
            .iter()
            .enumerate()
            .filter(|(_, p)| p.state.is_alive())
            .map(|(i, _)| i)
            .collect();

        for i in (1..alive_indices.len()).rev() {
            let j = self.rng.gen_range(0..=i);
            alive_indices.swap(i, j);
        }

        let mut pairs: Vec<(usize, usize, bool)> = Vec::new();
        let mut idx = 0;
        while idx + 1 < alive_indices.len() {
            pairs.push((alive_indices[idx], alive_indices[idx + 1], false));
            idx += 2;
        }
        if idx < alive_indices.len() && alive_indices.len() >= 2 {
            pairs.push((alive_indices[idx], alive_indices[0], true));
        }

        let mut reports = Vec::new();

        for (a_idx, b_idx, b_is_ghost) in pairs {
            let seed: u64 = self.rng.gen();
            let a_placements = self.players[a_idx].state.board_placements(Team::Player);
            let mut b_placements = self.players[b_idx].state.board_placements(Team::Enemy);
            for p in &mut b_placements {
                p.hex = mirror_hex_for_enemy(p.hex);
            }

            let mut all_placements = a_placements;
            all_placements.extend(b_placements);

            let mut sim = BattleSimulation::new((*self.config).clone(), &all_placements, seed);
            let result = sim.run_to_completion();

            let b_name = self.players[b_idx].state.name.clone();
            let a_id = self.players[a_idx].state.player_id;
            let b_id = self.players[b_idx].state.player_id;

            let a_outcome = if result.winner == Some(Team::Player) {
                RoundOutcome::Win
            } else {
                RoundOutcome::Loss
            };
            self.players[a_idx].state.hp =
                (self.players[a_idx].state.hp - result.player_damage_taken).max(0);
            if self.players[a_idx].state.is_alive() {
                self.players[a_idx]
                    .state
                    .grant_round_income(a_outcome, &self.config, &mut self.rng);
                if self.round.is_multiple_of(2) {
                    let orb = ItemId::BASE_ORBS[self.rng.gen_range(0..5)];
                    self.players[a_idx].state.item_bag.push(orb);
                }
            }

            let event_count = sim.events.len();
            let a_is_human = !self.players[a_idx].is_bot;
            let b_is_human = !self.players[b_idx].is_bot;

            if !b_is_ghost {
                let a_name = self.players[a_idx].state.name.clone();
                let b_result = result.flipped_perspective();
                let b_outcome = if b_result.winner == Some(Team::Player) {
                    RoundOutcome::Win
                } else {
                    RoundOutcome::Loss
                };
                self.players[b_idx].state.hp =
                    (self.players[b_idx].state.hp - b_result.player_damage_taken).max(0);
                if self.players[b_idx].state.is_alive() {
                    self.players[b_idx]
                        .state
                        .grant_round_income(b_outcome, &self.config, &mut self.rng);
                    if self.round.is_multiple_of(2) {
                        let orb = ItemId::BASE_ORBS[self.rng.gen_range(0..5)];
                        self.players[b_idx].state.item_bag.push(orb);
                    }
                }

                let (a_pl, b_pl) = if a_is_human {
                    (all_placements, Vec::new())
                } else if b_is_human {
                    (Vec::new(), all_placements)
                } else {
                    (Vec::new(), Vec::new())
                };
                let (a_ev, b_ev) = if a_is_human {
                    (sim.events, Vec::new())
                } else if b_is_human {
                    (Vec::new(), sim.events)
                } else {
                    (Vec::new(), Vec::new())
                };

                reports.push(BattleReport {
                    player_id: a_id,
                    opponent_name: b_name,
                    seed,
                    placements: a_pl,
                    result,
                    event_count,
                    events: a_ev,
                });
                reports.push(BattleReport {
                    player_id: b_id,
                    opponent_name: a_name,
                    seed,
                    placements: b_pl,
                    result: b_result,
                    event_count,
                    events: b_ev,
                });
            } else {
                reports.push(BattleReport {
                    player_id: a_id,
                    opponent_name: b_name,
                    seed,
                    placements: if a_is_human { all_placements } else { Vec::new() },
                    result,
                    event_count,
                    events: if a_is_human { sim.events } else { Vec::new() },
                });
            }
        }

        self.round += 1;
        reports
    }

    fn winner(&self) -> Option<&PlayerSlot> {
        let alive: Vec<_> = self.players.iter().filter(|p| p.state.is_alive()).collect();
        if alive.len() <= 1 {
            alive.into_iter().next()
        } else {
            None
        }
    }
}

/// Simple heuristic AI bot for 8-player PVP lobbies.
fn bot_take_prep_turn(ps: &mut PlayerState, rng: &mut ChaCha8Rng) {
    if ps.gold >= 12 && ps.level < 7 {
        let _ = ps.buy_xp();
    }

    for slot_idx in 0..ps.shop.len() {
        if ps.gold >= i32::from(ps.shop[slot_idx].cost) {
            let _ = ps.buy_shop_slot(slot_idx);
        }
    }

    ps.auto_fill_board();

    let base_indices: Vec<usize> = ps
        .item_bag
        .iter()
        .enumerate()
        .filter(|(_, it)| it.is_base_orb())
        .map(|(i, _)| i)
        .collect();
    if base_indices.len() >= 2 {
        let _ = ps.craft_items(base_indices[0], base_indices[1]);
    }

    while !ps.item_bag.is_empty() && !ps.board.is_empty() {
        let target_hex = ps.board[rng.gen_range(0..ps.board.len())].0;
        if ps.equip_item(0, UnitLocation::Board(target_hex)).is_err() {
            break;
        }
    }
}

fn run_simulated_match(seed: u64) -> Result<(), Box<dyn std::error::Error>> {
    let config = Arc::new(GameConfig::load_embedded()?);
    let mut room = MatchRoom::new(config, seed, None);

    println!("=== 五行自走棋 (Wuxing Auto-Chess) 8-Player Headless PVP Server ===");
    println!("Deterministic Match Seed: 0x{seed:016X}\n");

    while room.winner().is_none() && room.round <= 40 {
        let round_num = room.round;
        let reports = room.resolve_round();
        let alive_count = room.players.iter().filter(|p| p.state.is_alive()).count();
        let battle_count = reports.len().div_ceil(2);
        println!("Round {round_num:02} | Battles: {battle_count} | Alive: {alive_count}/8");

        // Print one line per unique matchup (first report of each pair)
        for rep in reports.iter().step_by(2) {
            let pname = &room.players[(rep.player_id - 1) as usize].state.name;
            let outcome = match rep.result.winner {
                Some(Team::Player) => "WIN ",
                Some(Team::Enemy) => "LOSS",
                None => "DRAW",
            };
            println!(
                "   [{pname}] vs [{}] -> {outcome} in {} ticks ({} events)",
                rep.opponent_name,
                rep.result.ticks_elapsed,
                rep.event_count
            );
        }
    }

    println!("\n=== Final Standings ===");
    let mut standings = room.lobby_summary();
    standings.sort_by(|a, b| b.hp.cmp(&a.hp).then(b.level.cmp(&a.level)));
    for (rank, p) in standings.iter().enumerate() {
        println!(
            "  #{:<2} {:<10} | HP: {:>3} | Lv.{} | Gold: {}",
            rank + 1,
            p.name,
            p.hp,
            p.level,
            p.gold
        );
    }
    Ok(())
}

async fn handle_client(stream: TcpStream, config: Arc<GameConfig>) {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    let room = Arc::new(Mutex::new(MatchRoom::new(
        config,
        0x2026_0505_8888,
        Some("Player1".into()),
    )));

    while let Ok(Some(line)) = lines.next_line().await {
        let cmd: ClientCommand = match serde_json::from_str(&line) {
            Ok(c) => c,
            Err(e) => {
                let err = ServerMessage::ActionError {
                    reason: format!("Invalid JSON command: {e}"),
                };
                if send_msg(&mut writer, &err).await.is_err() {
                    return;
                }
                continue;
            }
        };

        let responses: Vec<ServerMessage> = {
            let mut guard = room.lock().await;
            dispatch_command(&mut guard, cmd)
        };

        for msg in responses {
            if send_msg(&mut writer, &msg).await.is_err() {
                return;
            }
        }
    }
}

fn dispatch_command(guard: &mut MatchRoom, cmd: ClientCommand) -> Vec<ServerMessage> {
    let action_res: Result<(), &str> = match cmd {
        ClientCommand::JoinLobby { player_name } => {
            guard.players[0].state.name = player_name;
            return vec![
                ServerMessage::Welcome {
                    player_id: 1,
                    lobby: guard.lobby_summary(),
                },
                guard.state_sync_for_human(),
            ];
        }
        ClientCommand::BuyShopSlot { slot_idx } => {
            guard.players[0].state.buy_shop_slot(slot_idx).map(|_| ())
        }
        ClientCommand::RefreshShop => {
            let MatchRoom {
                players,
                rng,
                config,
                ..
            } = guard;
            players[0].state.refresh_shop(config, rng)
        }
        ClientCommand::BuyXp => guard.players[0].state.buy_xp(),
        ClientCommand::MoveUnit { from, to } => guard.players[0].state.move_unit(from, to),
        ClientCommand::SellUnit { loc } => {
            let MatchRoom {
                players, config, ..
            } = guard;
            players[0].state.sell_unit(loc, config).map(|_| ())
        }
        ClientCommand::CraftItems { idx_a, idx_b } => {
            guard.players[0].state.craft_items(idx_a, idx_b).map(|_| ())
        }
        ClientCommand::EquipItem { bag_idx, loc } => {
            guard.players[0].state.equip_item(bag_idx, loc).map(|_| ())
        }
        ClientCommand::ReadyForCombat => {
            let round = guard.round;
            let reports = guard.resolve_round();
            let mut msgs = Vec::new();
            if let Some(rep) = reports.into_iter().find(|r| r.player_id == 1) {
                msgs.push(ServerMessage::BattleResolved {
                    round,
                    opponent_name: rep.opponent_name,
                    seed: rep.seed,
                    placements: rep.placements,
                    result: rep.result,
                    events: rep.events,
                });
            }
            msgs.push(guard.state_sync_for_human());
            if let Some(w) = guard.winner() {
                msgs.push(ServerMessage::MatchFinished {
                    winner_name: w.state.name.clone(),
                    standings: guard.lobby_summary(),
                });
            }
            return msgs;
        }
    };

    match action_res {
        Ok(()) => vec![guard.state_sync_for_human()],
        Err(reason) => vec![ServerMessage::ActionError {
            reason: reason.to_string(),
        }],
    }
}

async fn send_msg(
    writer: &mut tokio::net::tcp::OwnedWriteHalf,
    msg: &ServerMessage,
) -> tokio::io::Result<()> {
    let mut json = serde_json::to_string(msg).map_err(tokio::io::Error::other)?;
    json.push('\n');
    writer.write_all(json.as_bytes()).await?;
    writer.flush().await
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--simulate-match") {
        return run_simulated_match(0x2026_0505_CAFE);
    }

    let addr = args
        .windows(2)
        .find(|w| w[0] == "--listen")
        .map(|w| w[1].as_str())
        .unwrap_or("127.0.0.1:7878");

    let config = Arc::new(GameConfig::load_embedded()?);
    let listener = TcpListener::bind(addr).await?;
    println!("Wuxing Auto-Chess Authoritative PVP Server listening on {addr}");
    println!("Tip: run with `--simulate-match` to benchmark a full headless 8-player PVP match.");

    loop {
        if let Ok((stream, peer)) = listener.accept().await {
            println!("Client connected: {peer}");
            let cfg = Arc::clone(&config);
            tokio::spawn(async move {
                handle_client(stream, cfg).await;
            });
        }
    }
}
