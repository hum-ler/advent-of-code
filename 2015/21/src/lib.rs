use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::str::FromStr;

    use anyhow::{Context, Result, bail};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let boss = input.parse()?;
        let player = Combatant::default();

        cheapest_winning_combo(&player, &boss)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let boss = input.parse()?;
        let player = Combatant::default();

        most_expensive_losing_combo(&player, &boss)
    }

    #[derive(Clone, Copy)]
    struct Item {
        price: u32,
        damage_modifier: u32,
        armour_modifier: u32,
    }

    const WEAPONS: [Item; 5] = [
        // Dagger
        Item {
            price: 8,
            damage_modifier: 4,
            armour_modifier: 0,
        },
        // Shortsword
        Item {
            price: 10,
            damage_modifier: 5,
            armour_modifier: 0,
        },
        // Warhammer
        Item {
            price: 25,
            damage_modifier: 6,
            armour_modifier: 0,
        },
        // Longsword
        Item {
            price: 40,
            damage_modifier: 7,
            armour_modifier: 0,
        },
        // Greataxe
        Item {
            price: 74,
            damage_modifier: 8,
            armour_modifier: 0,
        },
    ];

    const ARMOUR: [Item; 5] = [
        // Leather
        Item {
            price: 13,
            damage_modifier: 0,
            armour_modifier: 1,
        },
        // Chainmail
        Item {
            price: 31,
            damage_modifier: 0,
            armour_modifier: 2,
        },
        // Splintmail
        Item {
            price: 53,
            damage_modifier: 0,
            armour_modifier: 3,
        },
        // Bandedmail
        Item {
            price: 75,
            damage_modifier: 0,
            armour_modifier: 4,
        },
        // Platemail
        Item {
            price: 102,
            damage_modifier: 0,
            armour_modifier: 5,
        },
    ];

    const RINGS: [Item; 6] = [
        // Damage +1
        Item {
            price: 25,
            damage_modifier: 1,
            armour_modifier: 0,
        },
        // Damage +2
        Item {
            price: 50,
            damage_modifier: 2,
            armour_modifier: 0,
        },
        // Damage +3
        Item {
            price: 100,
            damage_modifier: 3,
            armour_modifier: 0,
        },
        // Defense +1
        Item {
            price: 20,
            damage_modifier: 0,
            armour_modifier: 1,
        },
        // Defense +2
        Item {
            price: 40,
            damage_modifier: 0,
            armour_modifier: 2,
        },
        // Defense +3
        Item {
            price: 80,
            damage_modifier: 0,
            armour_modifier: 3,
        },
    ];

    /// Sum of [Item]s.
    type CombinedInventory = Item;

    const EMPTY_INVENTORY: CombinedInventory = CombinedInventory {
        price: 0,
        damage_modifier: 0,
        armour_modifier: 0,
    };

    /// Lists all legitimate inventory combos.
    fn item_combos() -> impl Iterator<Item = CombinedInventory> {
        // 0..=1 armour.
        let armour = [&EMPTY_INVENTORY].into_iter().chain(ARMOUR.iter());

        // 0..=2 rings.
        let rings = [(&EMPTY_INVENTORY, &EMPTY_INVENTORY)]
            .into_iter()
            .chain(RINGS.iter().map(|ring| (ring, &EMPTY_INVENTORY)))
            .chain(RINGS.iter().array_combinations().map(|[a, b]| (a, b)));

        WEAPONS
            .iter()
            .cartesian_product(armour)
            .cartesian_product(rings)
            .map(flatten_nested_tuples_into_inventory)
    }

    /// Helper function that flattens 4 [Item]s into 1 [CombinedInventory].
    ///
    /// ((weapon, armour), (ring_1, ring_2))
    fn flatten_nested_tuples_into_inventory(
        tuples: ((&Item, &Item), (&Item, &Item)),
    ) -> CombinedInventory {
        CombinedInventory {
            price: tuples.0.0.price + tuples.0.1.price + tuples.1.0.price + tuples.1.1.price,
            damage_modifier: tuples.0.0.damage_modifier
                + tuples.0.1.damage_modifier
                + tuples.1.0.damage_modifier
                + tuples.1.1.damage_modifier,
            armour_modifier: tuples.0.0.armour_modifier
                + tuples.0.1.armour_modifier
                + tuples.1.0.armour_modifier
                + tuples.1.1.armour_modifier,
        }
    }

    /// Applies an inventory to a combatant.
    fn equip_inventory(combatant: &Combatant, inventory: &CombinedInventory) -> Combatant {
        Combatant {
            damage: combatant.damage + inventory.damage_modifier,
            armour: combatant.armour + inventory.armour_modifier,
            ..*combatant
        }
    }

    /// Finds the lowest price inventory that will result in the player winning.
    fn cheapest_winning_combo(player: &Combatant, boss: &Combatant) -> Result<u32> {
        item_combos()
            .filter_map(|inventory| {
                let equipped_player = equip_inventory(player, &inventory);

                player_is_victorious(&equipped_player, boss).then_some(inventory.price)
            })
            .min()
            .context("Cannot find cheapest inventory")
    }

    /// Finds the highest price inventory that will result in the playing losing.
    fn most_expensive_losing_combo(player: &Combatant, boss: &Combatant) -> Result<u32> {
        item_combos()
            .filter_map(|inventory| {
                let equipped_player = equip_inventory(player, &inventory);

                (!player_is_victorious(&equipped_player, boss)).then_some(inventory.price)
            })
            .max()
            .context("Cannot find more expensive inventory")
    }

    #[derive(Clone, Copy)]
    struct Combatant {
        hit_points: u32,
        damage: u32,
        armour: u32,
    }

    impl Default for Combatant {
        fn default() -> Self {
            Self {
                hit_points: 100,
                damage: 0,
                armour: 0,
            }
        }
    }

    impl FromStr for Combatant {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let mut combatant = Combatant::default();

            for line in s.lines() {
                if line.starts_with("Hit Points: ") {
                    combatant.hit_points = line.trim_start_matches("Hit Points: ").parse()?;
                } else if line.starts_with("Damage: ") {
                    combatant.damage = line.trim_start_matches("Damage: ").parse()?;
                } else if line.starts_with("Armor: ") {
                    combatant.armour = line.trim_start_matches("Armor: ").parse()?;
                } else {
                    bail!("Invalid input: {}", line);
                }
            }

            Ok(combatant)
        }
    }

    /// Resolves combat to see whether player prevails.
    fn player_is_victorious(player: &Combatant, boss: &Combatant) -> bool {
        let mut player_net_damage_per_turn = player.damage.saturating_sub(boss.armour);
        if player_net_damage_per_turn == 0 {
            player_net_damage_per_turn = 1;
        }

        let mut boss_net_damage_per_turn = boss.damage.saturating_sub(player.armour);
        if boss_net_damage_per_turn == 0 {
            boss_net_damage_per_turn = 1;
        }

        let mut player_hit_points = player.hit_points;
        let mut boss_hit_points = boss.hit_points;
        loop {
            // Player attacks first.
            boss_hit_points = boss_hit_points.saturating_sub(player_net_damage_per_turn);
            if boss_hit_points == 0 {
                return true;
            }

            // Boss attacks.
            player_hit_points = player_hit_points.saturating_sub(boss_net_damage_per_turn);
            if player_hit_points == 0 {
                return false;
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let player = Combatant {
                hit_points: 8,
                damage: 5,
                armour: 5,
            };
            let boss = Combatant {
                hit_points: 12,
                damage: 7,
                armour: 2,
            };

            assert!(player_is_victorious(&player, &boss));
        }
    }
}
