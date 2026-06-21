use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{
        cmp::{Ordering, Reverse},
        collections::HashMap,
        str::FromStr,
    };

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let mut groups = parse_input_into_groups(input)?;

        loop {
            match remaining_units(&groups) {
                (0, 0) => unreachable!("No remaining units in both armies"),
                (0, infection_units) => return Ok(infection_units),
                (immune_system_units, 0) => return Ok(immune_system_units),
                _ => fight(&mut groups),
            }
        }
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        // We have to check whether the combat reaches a stalemate between the armies.

        let mut groups = parse_input_into_groups(input)?;

        for boost in 1.. {
            let mut groups = boost_immune_system_damage(boost, &mut groups);

            let mut prev_remaining_units = remaining_units(&groups);
            loop {
                match prev_remaining_units {
                    (0, 0) => unreachable!("No remaining units in both armies"),
                    (0, _) => break,
                    (immune_system_units, 0) => return Ok(immune_system_units),
                    _ => fight(&mut groups),
                }

                let next_remaining_units = remaining_units(&groups);
                if next_remaining_units == prev_remaining_units {
                    break;
                } else {
                    prev_remaining_units = next_remaining_units;
                }
            }
        }

        unreachable!()
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum GroupId {
        ImmuneSystem(usize),
        Infection(usize),
    }

    #[derive(Clone, Copy, PartialEq)]
    enum DamageType {
        Bludgeoning,
        Cold,
        Fire,
        Radiation,
        Slashing,
    }

    impl FromStr for DamageType {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            match s {
                "bludgeoning" => Ok(DamageType::Bludgeoning),
                "cold" => Ok(DamageType::Cold),
                "fire" => Ok(DamageType::Fire),
                "radiation" => Ok(DamageType::Radiation),
                "slashing" => Ok(DamageType::Slashing),
                _ => Err(anyhow!("Invalid damage type: {}", s)),
            }
        }
    }

    #[derive(Clone, PartialEq)]
    struct Group {
        id: GroupId,
        units: u32,
        hit_points: u32,
        initiative: u32,
        damage: u32,
        damage_type: DamageType,
        weaknesses: Vec<DamageType>,
        immunities: Vec<DamageType>,
    }

    impl Group {
        fn try_new(input: &str, id: GroupId) -> Result<Self> {
            let Some((units, remainder)) = input.split_once(" units each with ") else {
                return Err(anyhow!("Cannot extract units from input: {}", input));
            };
            let units = units.parse()?;

            let Some((hit_points, remainder)) = remainder.split_once(" hit points") else {
                return Err(anyhow!(
                    "Cannot extract hit points from input: {}",
                    remainder
                ));
            };
            let hit_points = hit_points.parse()?;

            let Some((remainder, initiative)) = remainder.rsplit_once(" damage at initiative ")
            else {
                return Err(anyhow!(
                    "Cannot extract initiative from input: {}",
                    remainder
                ));
            };
            let initiative = initiative.parse()?;

            let Some((remainder, damage_type)) = remainder.rsplit_once(' ') else {
                return Err(anyhow!(
                    "Cannot extract damage type from input: {}",
                    remainder
                ));
            };
            let damage_type = damage_type.parse()?;

            let Some((weaknesses_immunities, damage)) =
                remainder.split_once("with an attack that does ")
            else {
                return Err(anyhow!(
                    "Cannot split input into weaknesses and immunities, and damage: {}",
                    remainder
                ));
            };
            let damage = damage.parse()?;

            let mut weaknesses = Vec::new();
            let mut immunities = Vec::new();
            for token in weaknesses_immunities
                .trim()
                .trim_start_matches('(')
                .trim_end_matches(')')
                .split_terminator("; ")
            {
                if token.starts_with("weak to ") {
                    let Some(token) = token.strip_prefix("weak to ") else {
                        return Err(anyhow!("Cannot extract weaknesses from input: {}", token));
                    };

                    weaknesses = token
                        .split_terminator(", ")
                        .map(str::parse)
                        .collect::<Result<Vec<_>>>()?;
                } else if token.starts_with("immune to ") {
                    let Some(token) = token.strip_prefix("immune to ") else {
                        return Err(anyhow!("Cannot extract immunities from input: {}", token));
                    };

                    immunities = token
                        .split_terminator(", ")
                        .map(str::parse)
                        .collect::<Result<Vec<_>>>()?;
                } else {
                    return Err(anyhow!("Invalid weaknesses or immunities: {}", token));
                }
            }

            Ok(Self {
                id,
                units,
                hit_points,
                initiative,
                damage,
                damage_type,
                weaknesses,
                immunities,
            })
        }

        fn effective_power(&self) -> u32 {
            self.damage * self.units
        }

        /// The damage that this [Group] would inflict on the given target, not accounting for
        /// whether the target has enough units to soak up all the damage.
        fn theoretical_damage(&self, target: &Group) -> u32 {
            if target.immunities.contains(&self.damage_type) {
                0
            } else if target.weaknesses.contains(&self.damage_type) {
                self.effective_power() * 2
            } else {
                self.effective_power()
            }
        }
    }

    fn parse_input_into_groups(input: &str) -> Result<Vec<Group>> {
        let Some((immune_system, infection)) = input.split_once("\n\n") else {
            return Err(anyhow!(
                "Cannot split input into immune system and infection: {}",
                input
            ));
        };
        if !immune_system.starts_with("Immune System:\n") {
            return Err(anyhow!("Invalid immune system: {}", immune_system));
        }
        if !infection.starts_with("Infection:\n") {
            return Err(anyhow!("Invalid infection: {}", infection));
        }

        let mut groups = immune_system
            .lines()
            .enumerate()
            .skip(1)
            .map(|(index, line)| Group::try_new(line, GroupId::ImmuneSystem(index)))
            .collect::<Result<Vec<_>>>()?;
        groups.extend(
            infection
                .lines()
                .enumerate()
                .skip(1)
                .map(|(index, line)| Group::try_new(line, GroupId::Infection(index)))
                .collect::<Result<Vec<_>>>()?,
        );

        Ok(groups)
    }

    /// Counts the remaining units in the immune system, and infection armies.
    fn remaining_units(groups: &[Group]) -> (u32, u32) {
        groups.iter().fold((0, 0), |acc, group| match group.id {
            GroupId::ImmuneSystem(_) => (acc.0 + group.units, acc.1),
            GroupId::Infection(_) => (acc.0, acc.1 + group.units),
        })
    }

    /// Conducts one round of combat (target selection and attack phases).
    fn fight(groups: &mut Vec<Group>) {
        let target_selection = target_selection_phase(groups);

        attack_phase(groups, target_selection);
    }

    fn find_group_by_id(id: GroupId, groups: &[Group]) -> Option<&Group> {
        groups.iter().find(|group| group.id == id)
    }

    fn find_group_by_id_mut(id: GroupId, groups: &mut [Group]) -> Option<&mut Group> {
        groups.iter_mut().find(|group| group.id == id)
    }

    fn remove_group_by_id(id: GroupId, groups: &mut Vec<Group>) {
        if let Some(pos) = groups.iter().position(|group| group.id == id) {
            groups.remove(pos);
        }
    }

    /// Arranges the given groups by target selection order.
    fn target_selection_order(groups: &[Group]) -> Vec<GroupId> {
        let mut target_selection_order = groups.iter().collect::<Vec<_>>();
        target_selection_order.sort_by(|a, b| {
            match b.effective_power().cmp(&a.effective_power()) {
                Ordering::Equal => {}
                ord => return ord,
            }

            b.initiative.cmp(&a.initiative)
        });

        target_selection_order
            .into_iter()
            .map(|group| group.id)
            .collect()
    }

    /// Arranges the given groups by attack order.
    fn attack_order(groups: &[Group]) -> Vec<GroupId> {
        let mut attack_order = groups.iter().collect::<Vec<_>>();
        attack_order.sort_by_key(|b| Reverse(b.initiative));

        attack_order.into_iter().map(|group| group.id).collect()
    }

    fn target_selection_phase(groups: &[Group]) -> HashMap<GroupId, GroupId> {
        let mut available_immune_system_targets = groups
            .iter()
            .filter(|group| matches!(group.id, GroupId::ImmuneSystem(_)))
            .collect::<Vec<_>>();
        let mut available_infection_targets = groups
            .iter()
            .filter(|group| matches!(group.id, GroupId::Infection(_)))
            .collect::<Vec<_>>();

        target_selection_order(groups)
            .into_iter()
            .filter_map(|attacker_id| {
                let attacker = find_group_by_id(attacker_id, groups)?;

                let defenders = match attacker_id {
                    GroupId::ImmuneSystem(_) => &mut available_infection_targets,
                    GroupId::Infection(_) => &mut available_immune_system_targets,
                };

                let target_id = defenders
                    .iter()
                    .filter(|defender| attacker.theoretical_damage(defender) > 0)
                    .max_by(|a, b| {
                        match attacker
                            .theoretical_damage(a)
                            .cmp(&attacker.theoretical_damage(b))
                        {
                            Ordering::Equal => {}
                            ord => return ord,
                        }

                        match a.effective_power().cmp(&b.effective_power()) {
                            Ordering::Equal => {}
                            ord => return ord,
                        }

                        a.initiative.cmp(&b.initiative)
                    })?
                    .id;
                let target_pos = defenders
                    .iter()
                    .position(|defender| defender.id == target_id)?;

                defenders.remove(target_pos);

                Some((attacker_id, target_id))
            })
            .collect()
    }

    fn attack_phase(groups: &mut Vec<Group>, target_selection: HashMap<GroupId, GroupId>) {
        for attacker_id in attack_order(groups) {
            let Some(&defender_id) = target_selection.get(&attacker_id) else {
                continue;
            };

            let (attacker, defender) = match (attacker_id, defender_id) {
                (GroupId::ImmuneSystem(_), GroupId::Infection(_)) => (
                    find_group_by_id(attacker_id, groups),
                    find_group_by_id(defender_id, groups),
                ),
                (GroupId::Infection(_), GroupId::ImmuneSystem(_)) => (
                    find_group_by_id(attacker_id, groups),
                    find_group_by_id(defender_id, groups),
                ),
                _ => unreachable!("Attacker and defender are from the same army"),
            };

            let Some(attacker) = attacker else {
                continue;
            };
            let Some(defender) = defender else {
                continue;
            };

            let remaining_units = defender
                .units
                .saturating_sub(attacker.theoretical_damage(defender) / defender.hit_points);

            if remaining_units > 0 {
                if let Some(defender) = find_group_by_id_mut(defender_id, groups) {
                    defender.units = remaining_units;
                }
            } else {
                remove_group_by_id(defender_id, groups);
            }
        }
    }

    fn boost_immune_system_damage(boost: u32, groups: &mut [Group]) -> Vec<Group> {
        let mut groups = groups.to_vec();

        groups.iter_mut().for_each(|group| {
            if let GroupId::ImmuneSystem(_) = group.id {
                group.damage += boost;
            }
        });

        groups
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"Immune System:
17 units each with 5390 hit points (weak to radiation, bludgeoning) with an attack that does 4507 fire damage at initiative 2
989 units each with 1274 hit points (immune to fire; weak to bludgeoning, slashing) with an attack that does 25 slashing damage at initiative 3

Infection:
801 units each with 4706 hit points (weak to radiation) with an attack that does 116 bludgeoning damage at initiative 1
4485 units each with 2961 hit points (immune to radiation; weak to fire, cold) with an attack that does 12 slashing damage at initiative 4";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 5216);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 51);
        }
    }
}
