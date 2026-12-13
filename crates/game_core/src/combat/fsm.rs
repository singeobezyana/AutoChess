use hexx::Hex;

use crate::aura::ActiveAuras;
use crate::combat::types::{
    BattleResult, CombatEvent, CombatUnit, Team, UnitState, UnitStatus, MAX_BATTLE_TICKS,
};
use crate::combat::BattleSimulation;
use crate::fixed_math::{fx_int, Fixed};
use crate::synergy::TeamSynergies;

impl BattleSimulation {
    pub(crate) fn step_unit_fsm(&mut self, uid: u32) {
        let Some(&entity) = self.entity_by_id.get(&uid) else {
            return;
        };
        let Some(state) = self.world.get::<CombatUnit>(entity).map(|u| u.state) else {
            return;
        };

        match state {
            UnitState::Dead { decay_ticks } => {
                if decay_ticks > 0 {
                    if let Some(mut u) = self.world.get_mut::<CombatUnit>(entity) {
                        u.state = UnitState::Dead {
                            decay_ticks: decay_ticks - 1,
                        };
                    }
                }
            }
            UnitState::Stunned { ticks_remaining } => {
                if let Some(mut u) = self.world.get_mut::<CombatUnit>(entity) {
                    u.state = if ticks_remaining <= 1 {
                        UnitState::Idle
                    } else {
                        UnitState::Stunned {
                            ticks_remaining: ticks_remaining - 1,
                        }
                    };
                }
            }
            UnitState::Moving {
                target_hex,
                ticks_remaining,
                total_ticks,
                from_hex,
            } => {
                if ticks_remaining <= 1 {
                    self.board.remove(from_hex, uid);
                    self.board.release_reservation(uid);
                    self.board.place(target_hex, uid);
                    if let Some(mut u) = self.world.get_mut::<CombatUnit>(entity) {
                        u.hex = target_hex;
                        u.state = UnitState::Idle;
                    }
                    self.events.push(CombatEvent::UnitMoved {
                        tick: self.tick,
                        unit_id: uid,
                        from: from_hex,
                        to: target_hex,
                    });
                } else if let Some(mut u) = self.world.get_mut::<CombatUnit>(entity) {
                    u.state = UnitState::Moving {
                        target_hex,
                        ticks_remaining: ticks_remaining - 1,
                        total_ticks,
                        from_hex,
                    };
                }
            }
            UnitState::Casting { ticks_remaining } => {
                if ticks_remaining <= 1 {
                    self.execute_spell(uid);
                    if let Some(mut u) = self.world.get_mut::<CombatUnit>(entity) {
                        if u.is_alive() {
                            u.state = UnitState::Idle;
                        }
                    }
                } else if let Some(mut u) = self.world.get_mut::<CombatUnit>(entity) {
                    u.state = UnitState::Casting {
                        ticks_remaining: ticks_remaining - 1,
                    };
                }
            }
            UnitState::AttackWindup {
                target_id,
                ticks_remaining,
            } => {
                if self.can_cast_spell(uid) {
                    self.start_casting(uid);
                    return;
                }
                if ticks_remaining <= 1 {
                    self.execute_basic_attack(uid, target_id);
                    let recovery_ticks = (|| {
                        let u = self.world.get::<CombatUnit>(entity)?;
                        let auras = self.world.get::<ActiveAuras>(entity)?;
                        let st = self.world.get::<UnitStatus>(entity)?;
                        Some((u.effective_attack_interval(auras, st) / 2).max(4))
                    })()
                    .unwrap_or(4);
                    if let Some(mut u) = self.world.get_mut::<CombatUnit>(entity) {
                        if u.is_alive() {
                            u.state = UnitState::AttackRecovery {
                                ticks_remaining: recovery_ticks,
                            };
                        }
                    }
                } else if let Some(mut u) = self.world.get_mut::<CombatUnit>(entity) {
                    u.state = UnitState::AttackWindup {
                        target_id,
                        ticks_remaining: ticks_remaining - 1,
                    };
                }
            }
            UnitState::AttackRecovery { ticks_remaining } => {
                if self.can_cast_spell(uid) {
                    self.start_casting(uid);
                    return;
                }
                if let Some(mut u) = self.world.get_mut::<CombatUnit>(entity) {
                    u.state = if ticks_remaining <= 1 {
                        UnitState::Idle
                    } else {
                        UnitState::AttackRecovery {
                            ticks_remaining: ticks_remaining - 1,
                        }
                    };
                }
            }
            UnitState::Idle => {
                if self.can_cast_spell(uid) {
                    self.start_casting(uid);
                    return;
                }
                self.decide_idle_action(uid);
            }
        }
    }

    fn can_cast_spell(&self, uid: u32) -> bool {
        let Some(&entity) = self.entity_by_id.get(&uid) else {
            return false;
        };
        self.world
            .get::<CombatUnit>(entity)
            .is_some_and(|u| u.is_alive() && u.mana >= fx_int(u.max_mana))
    }

    fn start_casting(&mut self, uid: u32) {
        let Some(&entity) = self.entity_by_id.get(&uid) else {
            return;
        };
        if let Some(mut u) = self.world.get_mut::<CombatUnit>(entity) {
            u.mana = Fixed::ZERO;
            u.state = UnitState::Casting { ticks_remaining: 6 };
        }
    }

    fn decide_idle_action(&mut self, uid: u32) {
        let Some(&entity) = self.entity_by_id.get(&uid) else {
            return;
        };
        let Some((team, my_hex, range, windup_ticks, slowed)) = (|| {
            let u = self.world.get::<CombatUnit>(entity)?;
            let auras = self.world.get::<ActiveAuras>(entity)?;
            let st = self.world.get::<UnitStatus>(entity)?;
            let interval = u.effective_attack_interval(auras, st);
            Some((
                u.team,
                u.hex,
                u.attack_range,
                (interval / 2).max(4),
                st.slow_ticks > 0,
            ))
        })() else {
            return;
        };

        let Some((target_id, target_hex, dist)) = self.find_nearest_enemy(team, my_hex) else {
            return;
        };

        if dist <= range {
            if let Some(mut u) = self.world.get_mut::<CombatUnit>(entity) {
                u.state = UnitState::AttackWindup {
                    target_id,
                    ticks_remaining: windup_ticks,
                };
            }
        } else if let Some(next_hex) =
            self.board
                .find_next_step_toward(uid, my_hex, target_hex, range)
        {
            self.board.reserve(next_hex, uid);
            let move_ticks = if slowed { 12 } else { 8 };
            if let Some(mut u) = self.world.get_mut::<CombatUnit>(entity) {
                u.state = UnitState::Moving {
                    target_hex: next_hex,
                    ticks_remaining: move_ticks,
                    total_ticks: move_ticks,
                    from_hex: my_hex,
                };
            }
        }
    }

    pub(crate) fn find_nearest_enemy(&self, my_team: Team, from_hex: Hex) -> Option<(u32, Hex, u32)> {
        let mut best: Option<(u32, u32, Hex)> = None;
        for (&uid, &entity) in &self.entity_by_id {
            let Some(u) = self.world.get::<CombatUnit>(entity) else {
                continue;
            };
            if u.team != my_team && u.is_alive() {
                let d = from_hex.unsigned_distance_to(u.hex);
                match best {
                    None => best = Some((d, uid, u.hex)),
                    Some((bd, buid, _)) if d < bd || (d == bd && uid < buid) => {
                        best = Some((d, uid, u.hex));
                    }
                    _ => {}
                }
            }
        }
        best.map(|(d, id, h)| (id, h, d))
    }

    pub(crate) fn team_synergies(&self, team: Team) -> &TeamSynergies {
        match team {
            Team::Player => &self.player_synergies,
            Team::Enemy => &self.enemy_synergies,
        }
    }

    pub(crate) fn check_battle_end(&mut self) {
        let mut p_alive = 0u32;
        let mut e_alive = 0u32;
        let mut p_stars = 0i32;
        let mut e_stars = 0i32;

        for &ent in self.entity_by_id.values() {
            let Some(u) = self.world.get::<CombatUnit>(ent) else {
                continue;
            };
            if u.is_alive() {
                match u.team {
                    Team::Player => {
                        p_alive += 1;
                        p_stars += i32::from(u.star);
                    }
                    Team::Enemy => {
                        e_alive += 1;
                        e_stars += i32::from(u.star);
                    }
                }
            }
        }

        if p_alive == 0 || e_alive == 0 || self.tick >= MAX_BATTLE_TICKS {
            let winner = if p_alive > 0 && e_alive == 0 {
                Some(Team::Player)
            } else if e_alive > 0 && p_alive == 0 {
                Some(Team::Enemy)
            } else {
                None
            };

            let player_damage_taken = if winner == Some(Team::Enemy) {
                2 + e_stars * 2
            } else if winner.is_none() {
                2
            } else {
                0
            };
            let enemy_damage_taken = if winner == Some(Team::Player) {
                2 + p_stars * 2
            } else if winner.is_none() {
                2
            } else {
                0
            };

            self.events.push(CombatEvent::BattleEnded {
                tick: self.tick,
                winner,
                surviving_player_units: p_alive,
                surviving_enemy_units: e_alive,
            });
            self.finished = Some(BattleResult {
                winner,
                ticks_elapsed: self.tick,
                surviving_player_units: p_alive,
                surviving_enemy_units: e_alive,
                player_damage_taken,
                enemy_damage_taken,
            });
        }
    }
}
