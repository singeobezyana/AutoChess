use hexx::Hex;

use crate::aura::ActiveAuras;
use crate::combat::types::{AttackKind, CombatEvent, CombatUnit, Team, UnitState, UnitStatus};
use crate::combat::BattleSimulation;
use crate::config::HeroTrait;
use crate::damage::{resolve_damage_pipeline, DamageInput, DamageOutcome};
use crate::elements::{Element, ElementalCounterEffect};
use crate::fixed_math::{fx_int, fx_pct, Fixed};
use crate::items::OrbEffect;
use crate::synergy::DerivedSynergy;

impl BattleSimulation {
    pub(crate) fn execute_basic_attack(&mut self, attacker_id: u32, target_id: u32) {
        let Some(&atk_entity) = self.entity_by_id.get(&attacker_id) else {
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

        let Some((
            atk_team,
            atk_hex,
            atk_elem,
            base_atk,
            aura_atk,
            dmg_amp,
            mut crit_pct,
            lifesteal_pct,
            primary_orb,
            mana_per_atk,
            is_ranged,
            atk_trait,
            trait_triggered,
        )) = (|| {
            let u = self.world.get::<CombatUnit>(atk_entity)?;
            let a = self.world.get::<ActiveAuras>(atk_entity)?;
            Some((
                u.team,
                u.hex,
                u.attack_element,
                u.base_atk,
                a.total_atk_bonus,
                u.dmg_amp,
                u.crit_chance_pct,
                u.lifesteal_pct,
                u.primary_orb,
                u.mana_per_attack,
                u.attack_range > 1,
                u.hero_trait,
                u.trait_triggered,
            ))
        })()
        else {
            return;
        };

        // WindwalkCrit (锐金剑圣): first basic attack is a guaranteed 220% crit!
        let mut crit_mult_pct = 175;
        if atk_trait == HeroTrait::WindwalkCrit && !trait_triggered {
            crit_pct = 100;
            crit_mult_pct = 220;
            if let Some(mut u) = self.world.get_mut::<CombatUnit>(atk_entity) {
                u.trait_triggered = true;
            }
        }

        let Some((tgt_hex, def_elem, tgt_armor, tgt_shield, has_corrosion_shred)) = (|| {
            let u = self.world.get::<CombatUnit>(tgt_entity)?;
            let a = self.world.get::<ActiveAuras>(tgt_entity)?;
            let s = self.world.get::<UnitStatus>(tgt_entity)?;
            Some((
                u.hex,
                u.element,
                u.effective_armor(a, s),
                u.shield,
                s.armor_shred_ticks > 0 && s.armor_shred_amount >= 5,
            ))
        })()
        else {
            return;
        };

        self.events.push(CombatEvent::UnitAttacked {
            tick: self.tick,
            attacker_id,
            target_id,
            attacker_hex: atk_hex,
            target_hex: tgt_hex,
            element: atk_elem,
            orb: primary_orb,
            is_ranged,
        });

        let input = DamageInput {
            base_damage: base_atk,
            flat_bonus: aura_atk,
            dmg_amp,
            crit_chance_pct: crit_pct,
            crit_mult_pct,
            dodge_chance_pct: 0,
            atk_element: atk_elem,
            def_element: def_elem,
            target_armor: tgt_armor,
            target_has_corrosion_shred: has_corrosion_shred,
            primary_orb,
            is_basic_attack: true,
            attacker_lifesteal_pct: lifesteal_pct,
            target_shield: tgt_shield,
        };

        let outcome = resolve_damage_pipeline(&input, &mut self.rng);
        self.apply_damage_outcome(
            attacker_id,
            target_id,
            atk_elem,
            &outcome,
            primary_orb,
            AttackKind::Basic,
        );

        // Attacker mana gain
        if let Some(mut u) = self.world.get_mut::<CombatUnit>(atk_entity) {
            u.mana = (u.mana + mana_per_atk).min(fx_int(u.max_mana));
        }

        // Five-Element Generation Link charging: +3 mana to downstream linked allies!
        self.trigger_generation_links(atk_team, attacker_id);

        // Flame Orb splash (35% AoE to enemies within 1 hex of target)
        if primary_orb == Some(OrbEffect::Flame) && !outcome.dodged {
            let splash_dmg = ((outcome.final_damage * 35) / 100).max(8);
            let splash_targets: Vec<u32> = self
                .entity_by_id
                .iter()
                .filter_map(|(&id, &ent)| {
                    if id == target_id {
                        return None;
                    }
                    let u = self.world.get::<CombatUnit>(ent)?;
                    if u.team != atk_team && u.is_alive() && u.hex.unsigned_distance_to(tgt_hex) <= 1
                    {
                        Some(id)
                    } else {
                        None
                    }
                })
                .collect();
            for sid in splash_targets {
                self.apply_raw_damage(attacker_id, sid, splash_dmg, Element::Fire);
            }
        }

        // Hero-specific on-attack passive traits
        self.apply_on_attack_trait(attacker_id, target_id, atk_team, atk_trait, base_atk, tgt_hex);

        // 天雷 (Wood+Fire): every 3rd attack or spell triggers Chain Lightning
        self.record_action_for_tian_lei(attacker_id, atk_team, tgt_hex);
    }

    fn apply_on_attack_trait(
        &mut self,
        attacker_id: u32,
        target_id: u32,
        atk_team: Team,
        atk_trait: HeroTrait,
        base_atk: Fixed,
        tgt_hex: Hex,
    ) {
        match atk_trait {
            HeroTrait::KeenEye => {
                if let Some(&ent) = self.entity_by_id.get(&attacker_id) {
                    if let Some(mut u) = self.world.get_mut::<CombatUnit>(ent) {
                        u.trait_stacks = u.trait_stacks.saturating_add(1);
                        if u.trait_stacks.is_multiple_of(2) && u.trait_stacks <= 10 {
                            u.attack_speed_pct += fx_int(12);
                        }
                    }
                }
            }
            HeroTrait::Pyroclasm => {
                if let Some(&tent) = self.entity_by_id.get(&target_id) {
                    if let Some(mut st) = self.world.get_mut::<UnitStatus>(tent) {
                        st.burn_dps = st.burn_dps.max(10);
                        st.burn_ticks = st.burn_ticks.max(40);
                    }
                }
            }
            HeroTrait::Permafrost => {
                if let Some(&tent) = self.entity_by_id.get(&target_id) {
                    if let Some(mut st) = self.world.get_mut::<UnitStatus>(tent) {
                        st.chill_stacks += 1;
                    }
                }
            }
            HeroTrait::PlagueMaster => {
                if let Some(&tent) = self.entity_by_id.get(&target_id) {
                    if let Some(mut st) = self.world.get_mut::<UnitStatus>(tent) {
                        st.poison_stacks += 1;
                    }
                }
            }
            HeroTrait::Earthshaker => {
                let trigger = self
                    .entity_by_id
                    .get(&attacker_id)
                    .and_then(|&ent| self.world.get_mut::<CombatUnit>(ent))
                    .is_some_and(|mut u| {
                        u.trait_stacks = u.trait_stacks.saturating_add(1);
                        u.trait_stacks.is_multiple_of(4)
                    });
                if trigger {
                    let cleave_dmg = (base_atk * fx_pct(160)).round().to_num::<i32>().max(20);
                    for eid in self.enemies_in_radius(atk_team, tgt_hex, 1) {
                        if eid != target_id {
                            self.apply_raw_damage(attacker_id, eid, cleave_dmg, Element::Earth);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub(crate) fn apply_damage_outcome(
        &mut self,
        attacker_id: u32,
        target_id: u32,
        atk_elem: Element,
        outcome: &DamageOutcome,
        orb: Option<OrbEffect>,
        kind: AttackKind,
    ) {
        let is_basic_attack = kind == AttackKind::Basic;

        self.events.push(CombatEvent::DamageDealt {
            tick: self.tick,
            attacker_id,
            target_id,
            amount: outcome.final_damage,
            shield_absorbed: outcome.shield_absorbed,
            is_crit: outcome.is_crit,
            dodged: outcome.dodged,
            element: atk_elem,
        });

        if outcome.dodged {
            return;
        }

        let Some(&tgt_entity) = self.entity_by_id.get(&target_id) else {
            return;
        };
        let mut died = false;
        let mut phoenix_revive = false;
        let Some((tgt_team, tgt_hex)) = self.world.get_mut::<CombatUnit>(tgt_entity).map(|mut u| {
            // IronBody (厚土武僧): takes 15% less HP damage while above 50% HP
            let hp_dmg = if u.hero_trait == HeroTrait::IronBody && u.hp * 2 > u.max_hp {
                (outcome.hp_damage * 85) / 100
            } else {
                outcome.hp_damage
            };
            u.shield = (u.shield - outcome.shield_absorbed).max(0);
            u.hp -= hp_dmg;
            let max_m = fx_int(u.max_mana);
            u.mana = (u.mana + fx_int(outcome.defender_mana_gain)).min(max_m);

            // DivineBulwark (圣金骑士): first time dropping below 40% HP gains 35% Max HP shield!
            if u.hero_trait == HeroTrait::DivineBulwark
                && !u.trait_triggered
                && u.hp > 0
                && u.hp * 100 <= u.max_hp * 40
            {
                u.trait_triggered = true;
                u.shield += (u.max_hp * 35) / 100;
            }

            if u.hp <= 0 {
                // RebirthEmber (焚天火凤): once per battle revives with 40% HP!
                if u.hero_trait == HeroTrait::RebirthEmber && !u.trait_triggered {
                    u.trait_triggered = true;
                    u.hp = ((u.max_hp * 40) / 100).max(1);
                    phoenix_revive = true;
                } else {
                    u.hp = 0;
                    died = true;
                }
            }
            (u.team, u.hex)
        }) else {
            return;
        };

        if phoenix_revive {
            let revived_hp = self
                .world
                .get::<CombatUnit>(tgt_entity)
                .map(|u| u.hp)
                .unwrap_or(1);
            self.events.push(CombatEvent::UnitRevived {
                tick: self.tick,
                unit_id: target_id,
                hex: tgt_hex,
                hp: revived_hp,
            });
            for eid in self.enemies_in_radius(tgt_team, tgt_hex, 1) {
                self.apply_raw_damage(target_id, eid, 180, Element::Fire);
            }
        }

        // Attacker lifesteal
        if outcome.lifesteal_heal > 0 && attacker_id > 0 {
            if let Some(&atk_ent) = self.entity_by_id.get(&attacker_id) {
                if let Some(mut u) = self.world.get_mut::<CombatUnit>(atk_ent) {
                    if u.is_alive() {
                        u.hp = (u.hp + outcome.lifesteal_heal).min(u.max_hp);
                    }
                }
            }
        }

        // Orb secondary effects
        if is_basic_attack {
            match orb {
                Some(OrbEffect::Corrosion) => {
                    if let Some(mut st) = self.world.get_mut::<UnitStatus>(tgt_entity) {
                        st.armor_shred_amount = st.armor_shred_amount.max(5);
                        st.armor_shred_ticks = 80; // 4 seconds
                    }
                }
                Some(OrbEffect::Frost) => {
                    if let Some(mut st) = self.world.get_mut::<UnitStatus>(tgt_entity) {
                        st.slow_ticks = st.slow_ticks.max(60); // 3 seconds
                    }
                }
                Some(OrbEffect::Soul) => {
                    if let Some(mut u) = self.world.get_mut::<CombatUnit>(tgt_entity) {
                        u.mana = (u.mana - fx_int(12)).max(Fixed::ZERO);
                    }
                }
                _ => {}
            }
        }

        // Five-Element Counter tactical effects
        match outcome.counter_effect {
            Some(ElementalCounterEffect::WaterChillAndManaBurn) => {
                if let Some(mut st) = self.world.get_mut::<UnitStatus>(tgt_entity) {
                    st.slow_ticks = st.slow_ticks.max(40);
                }
                if let Some(mut u) = self.world.get_mut::<CombatUnit>(tgt_entity) {
                    u.mana = (u.mana - fx_int(6)).max(Fixed::ZERO);
                }
            }
            Some(ElementalCounterEffect::FireBurnDot) => {
                if let Some(mut st) = self.world.get_mut::<UnitStatus>(tgt_entity) {
                    st.burn_dps = st.burn_dps.max(18);
                    st.burn_ticks = 60; // 3 seconds
                }
            }
            Some(ElementalCounterEffect::EarthStun) if is_basic_attack => {
                self.apply_stun(target_id, 10); // 0.5s brief stun
            }
            _ => {}
        }

        // Derived synergies on hit: 玄冰 (Chill -> Freeze) & 剧毒 (Poison stacks)
        if attacker_id > 0 {
            if let Some(atk_team) = self
                .entity_by_id
                .get(&attacker_id)
                .and_then(|&ent| self.world.get::<CombatUnit>(ent))
                .map(|u| u.team)
            {
                let xuan_bing_tier = self
                    .team_synergies(atk_team)
                    .derived_tier(DerivedSynergy::XuanBing);
                let ju_du_tier = self
                    .team_synergies(atk_team)
                    .derived_tier(DerivedSynergy::JuDu);

                if xuan_bing_tier > 0 {
                    let should_freeze = self
                        .world
                        .get_mut::<UnitStatus>(tgt_entity)
                        .is_some_and(|mut st| {
                            st.chill_stacks += 1;
                            if st.chill_stacks >= 3 {
                                st.chill_stacks = 0;
                                true
                            } else {
                                false
                            }
                        });
                    if should_freeze {
                        let freeze_ticks = if xuan_bing_tier >= 2 { 35 } else { 30 };
                        self.apply_stun(target_id, freeze_ticks);
                        self.events.push(CombatEvent::UnitFrozen {
                            tick: self.tick,
                            unit_id: target_id,
                            ticks: freeze_ticks,
                        });
                    }
                }

                if is_basic_attack && ju_du_tier > 0 {
                    if let Some(mut st) = self.world.get_mut::<UnitStatus>(tgt_entity) {
                        st.poison_stacks += if ju_du_tier >= 2 { 2 } else { 1 };
                    }
                }
            }
        }

        if died {
            self.handle_unit_death(target_id, tgt_team, tgt_hex);
        }
    }

    pub(crate) fn apply_raw_damage(
        &mut self,
        attacker_id: u32,
        target_id: u32,
        amount: i32,
        element: Element,
    ) {
        let Some(&tgt_entity) = self.entity_by_id.get(&target_id) else {
            return;
        };
        let mut died = false;
        let mut shield_absorbed = 0;
        let Some((tgt_team, tgt_hex)) =
            self.world.get_mut::<CombatUnit>(tgt_entity).and_then(|mut u| {
                if !u.is_alive() {
                    return None;
                }
                shield_absorbed = u.shield.min(amount);
                u.shield -= shield_absorbed;
                u.hp -= amount - shield_absorbed;
                if u.hp <= 0 {
                    u.hp = 0;
                    died = true;
                }
                Some((u.team, u.hex))
            })
        else {
            return;
        };
        self.events.push(CombatEvent::DamageDealt {
            tick: self.tick,
            attacker_id,
            target_id,
            amount,
            shield_absorbed,
            is_crit: false,
            dodged: false,
            element,
        });
        if died {
            self.handle_unit_death(target_id, tgt_team, tgt_hex);
        }
    }

    pub(crate) fn apply_stun(&mut self, target_id: u32, ticks: u32) {
        let Some(&tgt_entity) = self.entity_by_id.get(&target_id) else {
            return;
        };
        let Some(mut u) = self.world.get_mut::<CombatUnit>(tgt_entity) else {
            return;
        };
        if !u.is_alive() {
            return;
        }
        // 玄铁 synergy: immune to CC while shield is active!
        if u.xuan_tie_cc_immune && u.shield > 0 {
            return;
        }
        let next_ticks = match u.state {
            UnitState::Stunned { ticks_remaining } => ticks_remaining.max(ticks),
            _ => ticks,
        };
        u.state = UnitState::Stunned {
            ticks_remaining: next_ticks,
        };
    }

    fn handle_unit_death(&mut self, unit_id: u32, team: Team, hex: Hex) {
        let Some(&ent) = self.entity_by_id.get(&unit_id) else {
            return;
        };
        let already_dead = self
            .world
            .get_mut::<CombatUnit>(ent)
            .is_none_or(|mut u| {
                if matches!(u.state, UnitState::Dead { .. }) {
                    true
                } else {
                    u.state = UnitState::Dead { decay_ticks: 20 };
                    false
                }
            });
        if already_dead {
            return;
        }

        self.board.remove(hex, unit_id);
        self.board.release_reservation(unit_id);

        self.events.push(CombatEvent::UnitDied {
            tick: self.tick,
            unit_id,
            team,
            hex,
        });

        // 熔岩 (Fire+Earth): death spawns a Lava hex at the unit's position
        let rong_yan_tier = self.team_synergies(team).derived_tier(DerivedSynergy::RongYan);
        if rong_yan_tier > 0 {
            self.spawn_lava_tile(hex, team, if rong_yan_tier >= 2 { 8 } else { 5 });
        }
    }
}
