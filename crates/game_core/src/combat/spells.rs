use hexx::Hex;

use crate::aura::ActiveAuras;
use crate::blessings::BlessingId;
use crate::combat::types::{AttackKind, CombatEvent, CombatUnit, LavaTile, Team, UnitStatus};
use crate::combat::BattleSimulation;
use crate::config::{HeroTrait, SpellKind};
use crate::damage::{resolve_damage_pipeline, DamageInput};
use crate::elements::Element;
use crate::fixed_math::{fx_int, fx_pct, Fixed};
use crate::synergy::DerivedSynergy;

impl BattleSimulation {
    pub(crate) fn execute_spell(&mut self, caster_id: u32) {
        let Some(&entity) = self.entity_by_id.get(&caster_id) else {
            return;
        };
        let Some((team, caster_hex, unit_def_id, spell_power_pct, atk_elem, base_atk)) =
            self.world.get::<CombatUnit>(entity).and_then(|u| {
                u.is_alive().then(|| {
                    (
                        u.team,
                        u.hex,
                        u.unit_def_id.clone(),
                        u.spell_power_pct,
                        u.attack_element,
                        u.base_atk,
                    )
                })
            })
        else {
            return;
        };

        let Some(spell) = self.config.unit(&unit_def_id).map(|d| d.spell.clone()) else {
            return;
        };

        self.events.push(CombatEvent::SpellCast {
            tick: self.tick,
            caster_id,
            spell_name: spell.name,
            caster_hex,
            element: atk_elem,
        });

        // Five-Element Generation Link charging on spell cast too!
        self.trigger_generation_links(team, caster_id);

        // 熔岩 (Fire + Earth): casting spawns a Lava hex under nearest enemy
        let rong_yan_tier = self.team_synergies(team).derived_tier(DerivedSynergy::RongYan);
        let nearest_enemy_hex = self
            .find_nearest_enemy(team, caster_hex)
            .map(|(_, h, _)| h);
        if rong_yan_tier > 0 {
            if let Some(enemy_hex) = nearest_enemy_hex {
                self.spawn_lava_tile(enemy_hex, team, if rong_yan_tier >= 2 { 8 } else { 5 });
            }
        }

        let sp_mult = spell_power_pct / fx_int(100);

        match spell.kind {
            SpellKind::ArmorShredStrike {
                damage_mult_pct,
                armor_shred,
                duration_ticks,
            } => {
                if let Some((tid, _, _)) = self.find_nearest_enemy(team, caster_hex) {
                    let raw = (base_atk * fx_pct(damage_mult_pct) * sp_mult)
                        .round()
                        .to_num::<i32>();
                    self.apply_spell_damage(caster_id, tid, raw, atk_elem);
                    if let Some(&tent) = self.entity_by_id.get(&tid) {
                        if let Some(mut st) = self.world.get_mut::<UnitStatus>(tent) {
                            st.armor_shred_amount = st.armor_shred_amount.max(armor_shred);
                            st.armor_shred_ticks = st.armor_shred_ticks.max(duration_ticks);
                        }
                    }
                }
            }
            SpellKind::MultiShot {
                targets,
                damage_mult_pct,
            } => {
                let mut enemies: Vec<(u32, u32)> = self
                    .entity_by_id
                    .iter()
                    .filter_map(|(&id, &ent)| {
                        let u = self.world.get::<CombatUnit>(ent)?;
                        if u.team != team && u.is_alive() {
                            Some((caster_hex.unsigned_distance_to(u.hex), id))
                        } else {
                            None
                        }
                    })
                    .collect();
                enemies.sort_unstable();
                let raw = (base_atk * fx_pct(damage_mult_pct)).round().to_num::<i32>();
                for (_, tid) in enemies.into_iter().take(targets) {
                    self.apply_spell_damage(caster_id, tid, raw, atk_elem);
                }
            }
            SpellKind::HealLowestAlly { amount } => {
                let heal_amt = (fx_int(amount) * sp_mult).round().to_num::<i32>();
                let mut best: Option<(i32, u32)> = None;
                for (&id, &ent) in &self.entity_by_id {
                    let Some(u) = self.world.get::<CombatUnit>(ent) else {
                        continue;
                    };
                    if u.team == team && u.is_alive() {
                        let missing = u.max_hp - u.hp;
                        match best {
                            None => best = Some((missing, id)),
                            Some((bm, _)) if missing > bm => best = Some((missing, id)),
                            _ => {}
                        }
                    }
                }
                if let Some((_, ally_id)) = best {
                    if let Some(&aent) = self.entity_by_id.get(&ally_id) {
                        if let Some(mut u) = self.world.get_mut::<CombatUnit>(aent) {
                            let actual = (u.max_hp - u.hp).min(heal_amt).max(0);
                            u.hp += actual;
                            if actual > 0 {
                                self.events.push(CombatEvent::UnitHealed {
                                    tick: self.tick,
                                    unit_id: ally_id,
                                    amount: actual,
                                });
                            }
                        }
                    }
                }
            }
            SpellKind::AoeNuke { damage, radius_hex } => {
                let center = nearest_enemy_hex.unwrap_or(caster_hex);
                let raw = (fx_int(damage) * sp_mult).round().to_num::<i32>();
                let targets = self.enemies_in_radius(team, center, radius_hex);
                for tid in targets {
                    self.apply_spell_damage(caster_id, tid, raw, atk_elem);
                }
            }
            SpellKind::SelfShieldAndTaunt { shield, stun_ticks } => {
                let sh = (fx_int(shield) * sp_mult).round().to_num::<i32>();
                if let Some(mut u) = self.world.get_mut::<CombatUnit>(entity) {
                    u.shield += sh;
                }
                for tid in self.enemies_in_radius(team, caster_hex, 1) {
                    self.apply_stun(tid, stun_ticks);
                }
            }
            SpellKind::SingleStunNuke { damage, stun_ticks } => {
                if let Some((tid, _, _)) = self.find_nearest_enemy(team, caster_hex) {
                    let raw = (fx_int(damage) * sp_mult).round().to_num::<i32>();
                    self.apply_spell_damage(caster_id, tid, raw, atk_elem);
                    self.apply_stun(tid, stun_ticks);
                }
            }
            SpellKind::FrostNova {
                damage,
                radius_hex,
                slow_ticks,
            } => {
                let center = nearest_enemy_hex.unwrap_or(caster_hex);
                let raw = (fx_int(damage) * sp_mult).round().to_num::<i32>();
                for tid in self.enemies_in_radius(team, center, radius_hex) {
                    self.apply_spell_damage(caster_id, tid, raw, atk_elem);
                    if let Some(&tent) = self.entity_by_id.get(&tid) {
                        if let Some(mut st) = self.world.get_mut::<UnitStatus>(tent) {
                            st.slow_ticks = st.slow_ticks.max(slow_ticks);
                            st.chill_stacks += 1;
                        }
                    }
                }
            }
            SpellKind::AoeStun {
                damage,
                radius_hex,
                stun_ticks,
            } => {
                let raw = (fx_int(damage) * sp_mult).round().to_num::<i32>();
                for tid in self.enemies_in_radius(team, caster_hex, radius_hex) {
                    self.apply_spell_damage(caster_id, tid, raw, atk_elem);
                    self.apply_stun(tid, stun_ticks);
                }
            }
            SpellKind::ChainLightning { damage, bounces } => {
                let raw = (fx_int(damage) * sp_mult).round().to_num::<i32>();
                self.trigger_chain_lightning(caster_id, team, caster_hex, raw, bounces);
            }
        }

        // Hero-specific on-cast passive traits
        self.apply_on_cast_trait(caster_id, team, caster_hex);

        // 天雷 (Wood+Fire): every 3rd attack or spell triggers Chain Lightning
        self.record_action_for_tian_lei(
            caster_id,
            team,
            nearest_enemy_hex.unwrap_or(caster_hex),
        );
    }

    fn apply_on_cast_trait(&mut self, caster_id: u32, team: Team, caster_hex: Hex) {
        let Some(&ent) = self.entity_by_id.get(&caster_id) else {
            return;
        };
        let Some(hero_trait) = self.world.get::<CombatUnit>(ent).map(|u| u.hero_trait) else {
            return;
        };
        match hero_trait {
            HeroTrait::SpringFountain => {
                let allies: Vec<u32> = self
                    .entity_by_id
                    .iter()
                    .filter_map(|(&id, &aent)| {
                        if id == caster_id {
                            return None;
                        }
                        let u = self.world.get::<CombatUnit>(aent)?;
                        (u.team == team
                            && u.is_alive()
                            && u.hex.unsigned_distance_to(caster_hex) <= 1)
                            .then_some(id)
                    })
                    .collect();
                for aid in allies {
                    if let Some(&aent) = self.entity_by_id.get(&aid) {
                        if let Some(mut u) = self.world.get_mut::<CombatUnit>(aent) {
                            u.mana = (u.mana + fx_int(12)).min(fx_int(u.max_mana));
                        }
                    }
                }
            }
            HeroTrait::FlameTempo => {
                if let Some(mut u) = self.world.get_mut::<CombatUnit>(ent) {
                    if u.trait_stacks < 2 {
                        u.trait_stacks += 1;
                        u.attack_speed_pct += fx_int(25);
                    }
                }
            }
            HeroTrait::AvatarForm => {
                if let Some(mut u) = self.world.get_mut::<CombatUnit>(ent) {
                    if u.trait_stacks < 2 {
                        u.trait_stacks += 1;
                        u.base_armor += fx_int(6);
                        u.base_atk += fx_int(20);
                    }
                }
            }
            _ => {}
        }
    }

    pub(crate) fn record_action_for_tian_lei(&mut self, actor_id: u32, team: Team, origin_hex: Hex) {
        let Some(&actor_ent) = self.entity_by_id.get(&actor_id) else {
            return;
        };
        let Some(action_count) = self.world.get_mut::<UnitStatus>(actor_ent).map(|mut st| {
            st.attack_counter += 1;
            st.attack_counter
        }) else {
            return;
        };
        let tian_lei_tier = self.team_synergies(team).derived_tier(DerivedSynergy::TianLei);
        if tian_lei_tier > 0 && action_count.is_multiple_of(3) {
            let dmg = if tian_lei_tier >= 2 { 130 } else { 75 };
            let bounces = if tian_lei_tier >= 2 { 4 } else { 3 };
            self.trigger_chain_lightning(actor_id, team, origin_hex, dmg, bounces);
        }
    }

    fn apply_spell_damage(
        &mut self,
        caster_id: u32,
        target_id: u32,
        raw_damage: i32,
        atk_elem: Element,
    ) {
        let Some(&atk_entity) = self.entity_by_id.get(&caster_id) else {
            return;
        };
        let Some(&tgt_entity) = self.entity_by_id.get(&target_id) else {
            return;
        };
        if !self
            .world
            .get::<CombatUnit>(tgt_entity)
            .is_some_and(CombatUnit::is_alive)
        {
            return;
        }
        let Some(dmg_amp) = self.world.get::<CombatUnit>(atk_entity).map(|u| u.dmg_amp) else {
            return;
        };
        let Some((def_elem, tgt_armor, tgt_shield)) = (|| {
            let u = self.world.get::<CombatUnit>(tgt_entity)?;
            let a = self.world.get::<ActiveAuras>(tgt_entity)?;
            let s = self.world.get::<UnitStatus>(tgt_entity)?;
            Some((u.element, u.effective_armor(a, s), u.shield))
        })()
        else {
            return;
        };

        let input = DamageInput {
            base_damage: fx_int(raw_damage),
            flat_bonus: Fixed::ZERO,
            dmg_amp,
            crit_chance_pct: 0,
            crit_mult_pct: 150,
            dodge_chance_pct: 0,
            atk_element: atk_elem,
            def_element: def_elem,
            target_armor: tgt_armor,
            target_has_corrosion_shred: false,
            primary_orb: None,
            is_basic_attack: false,
            attacker_lifesteal_pct: 0,
            target_shield: tgt_shield,
        };
        let outcome = resolve_damage_pipeline(&input, &mut self.rng);
        self.apply_damage_outcome(
            caster_id,
            target_id,
            atk_elem,
            &outcome,
            None,
            AttackKind::Spell,
        );
    }

    pub(crate) fn spawn_lava_tile(&mut self, hex: Hex, owner_team: Team, pct_hp_per_sec: i32) {
        if let Some(existing) = self
            .lava_tiles
            .iter_mut()
            .find(|t| t.hex == hex && t.owner_team == owner_team)
        {
            existing.ticks_remaining = 100;
            return;
        }
        self.lava_tiles.push(LavaTile {
            hex,
            owner_team,
            ticks_remaining: 100, // 5 seconds
            pct_hp_per_sec,
        });
        self.events.push(CombatEvent::LavaSpawned {
            tick: self.tick,
            hex,
            owner_team,
        });
    }

    fn trigger_chain_lightning(
        &mut self,
        source_id: u32,
        team: Team,
        origin_hex: Hex,
        damage: i32,
        bounces: usize,
    ) {
        let mut enemies: Vec<(u32, u32, Hex)> = self
            .entity_by_id
            .iter()
            .filter_map(|(&id, &ent)| {
                let u = self.world.get::<CombatUnit>(ent)?;
                if u.team != team && u.is_alive() {
                    Some((origin_hex.unsigned_distance_to(u.hex), id, u.hex))
                } else {
                    None
                }
            })
            .collect();
        enemies.sort_by_key(|&(d, id, _)| (d, id));

        let chosen: Vec<(u32, Hex)> = enemies
            .into_iter()
            .take(bounces)
            .map(|(_, id, h)| (id, h))
            .collect();

        if chosen.is_empty() {
            return;
        }
        let target_ids: Vec<u32> = chosen.iter().map(|&(tid, _)| tid).collect();
        self.events.push(CombatEvent::ChainLightning {
            tick: self.tick,
            source_id,
            targets: chosen,
        });
        for tid in target_ids {
            self.apply_spell_damage(source_id, tid, damage, Element::Fire);
        }
    }

    pub(crate) fn trigger_generation_links(&mut self, team: Team, source_id: u32) {
        let downstream = match team {
            Team::Player => self.player_formation.downstream_of(source_id),
            Team::Enemy => self.enemy_formation.downstream_of(source_id),
        };
        let mana_gain = if team == Team::Player
            && self.player_blessings.contains(&BlessingId::WuxingResonance)
        {
            6
        } else {
            3
        };
        for target_id in downstream {
            if let Some(&ent) = self.entity_by_id.get(&target_id) {
                if let Some(mut u) = self.world.get_mut::<CombatUnit>(ent) {
                    if u.is_alive() {
                        u.mana = (u.mana + fx_int(mana_gain)).min(fx_int(u.max_mana));
                        self.events.push(CombatEvent::GenerationCharge {
                            tick: self.tick,
                            source_id,
                            target_id,
                            mana_gain,
                        });
                    }
                }
            }
        }
    }

    pub(crate) fn enemies_in_radius(&self, my_team: Team, center: Hex, radius: u32) -> Vec<u32> {
        self.entity_by_id
            .iter()
            .filter_map(|(&id, &ent)| {
                let u = self.world.get::<CombatUnit>(ent)?;
                if u.team != my_team && u.is_alive() && u.hex.unsigned_distance_to(center) <= radius
                {
                    Some(id)
                } else {
                    None
                }
            })
            .collect()
    }
}
