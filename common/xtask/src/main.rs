use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct SolutionInfo {
    year: u16,
    day: u8,
    has_part_1: bool,
    has_part_2: bool,
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        1 => sync_solutions()?,
        3 => {
            let year: u16 = args[1].parse().context("Invalid year format")?;
            let day: u8 = args[2].parse().context("Invalid day format")?;
            if !(2015..=2030).contains(&year) {
                bail!("Year must be between 2015 and 2030");
            }
            if !(1..=25).contains(&day) {
                bail!("Day must be between 1 and 25");
            }
            init_solution(year, day)?;
            sync_solutions()?;
        }
        _ => bail!("Usage:\n  cargo xtask\n  cargo xtask <YEAR> <DAY>"),
    }

    Ok(())
}

fn find_workspace_root() -> Result<PathBuf> {
    let mut dir = env::current_dir()?;
    loop {
        if dir.join("Cargo.toml").exists() {
            let content = fs::read_to_string(dir.join("Cargo.toml"))?;
            if content.contains("[workspace]") {
                return Ok(dir);
            }
        }
        if !dir.pop() {
            break;
        }
    }
    bail!("Could not find workspace root containing Cargo.toml with [workspace]")
}

fn register_workspace_member(root: &Path, year: u16) -> Result<()> {
    let cargo_toml_path = root.join("Cargo.toml");
    let content = fs::read_to_string(&cargo_toml_path)?;
    let member_str = format!("    \"{}/*\",", year);

    if content.contains(&format!("\"{}/*\"", year)) {
        return Ok(()); // Already registered
    }

    let mut lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
    let mut insert_index = None;
    let mut in_members = false;

    for (i, line) in lines.iter().enumerate() {
        if line.trim().starts_with("members = [") {
            in_members = true;
            continue;
        }
        if in_members && line.trim().starts_with("]") {
            insert_index = Some(i);
            break;
        }
    }

    if let Some(idx) = insert_index {
        lines.insert(idx, member_str);
        fs::write(&cargo_toml_path, lines.join("\n") + "\n")?;
        println!("Registered \"{}/*\" in workspace root Cargo.toml", year);
    } else {
        bail!("Could not find workspace members list in root Cargo.toml");
    }

    Ok(())
}

fn init_solution(year: u16, day: u8) -> Result<()> {
    let root = find_workspace_root()?;
    let crate_dir = root.join(year.to_string()).join(day.to_string());

    if crate_dir.exists() {
        bail!("Solution directory already exists: {:?}", crate_dir);
    }

    let src_dir = crate_dir.join("src");
    fs::create_dir_all(&src_dir)?;

    // Write day src/lib.rs solution template.
    let template = r#"use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::Result;

    pub(super) fn part_1(input: &str) -> Result<i32> {
        todo!()
    }

    pub(super) fn part_2(input: &str) -> Result<i32> {
        todo!()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "PLACEHOLDER";

            assert_eq!(part_1(input).unwrap(), 0);
        }

        #[test]
        fn example_2() {
            let input = "PLACEHOLDER";

            assert_eq!(part_2(input).unwrap(), 0);
        }
    }
}
"#;
    fs::write(src_dir.join("lib.rs"), template)?;

    // Write day Cargo.toml.
    let cargo_toml = format!(
        r#"[package]
name = "aoc-{}-{}"
version = "0.1.0"
edition = "2024"

[dependencies]
anyhow.workspace = true
"#,
        year, day
    );
    fs::write(crate_dir.join("Cargo.toml"), cargo_toml)?;

    // Register the year in workspace members.
    register_workspace_member(&root, year)?;

    println!("Initialised solution for Year {}, Day {}", year, day);
    Ok(())
}

fn sync_solutions() -> Result<()> {
    let root = find_workspace_root()?;
    let mut solutions = Vec::new();

    for entry in fs::read_dir(&root)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let year_name = entry.file_name();
        let year_str = year_name.to_string_lossy();
        let Ok(year) = year_str.parse::<u16>() else {
            continue;
        };

        for sub_entry in fs::read_dir(&path)? {
            let sub_entry = sub_entry?;
            let sub_path = sub_entry.path();
            if !sub_path.is_dir() {
                continue;
            }
            let day_name = sub_entry.file_name();
            let day_str = day_name.to_string_lossy();
            let Ok(day) = day_str.parse::<u8>() else {
                continue;
            };

            let lib_path = sub_path.join("src/lib.rs");
            if sub_path.join("Cargo.toml").exists() && lib_path.exists() {
                let lib_content = fs::read_to_string(&lib_path)?;
                let has_part_1 = lib_content.contains("pub fn part_1");
                let has_part_2 = lib_content.contains("pub fn part_2");
                solutions.push(SolutionInfo {
                    year,
                    day,
                    has_part_1,
                    has_part_2,
                });
            }
        }
    }

    solutions.sort();

    // 1. Write common/router/Cargo.toml.
    let mut deps = String::new();
    for sol in &solutions {
        deps.push_str(&format!(
            "aoc-{}-{}.path = \"../../{}/{}\"\n",
            sol.year, sol.day, sol.year, sol.day
        ));
    }

    let cargo_toml_content = format!(
        r#"# This file is automatically generated by cargo xtask. Do not edit manually.

[package]
name = "aoc-common-router"
version = "0.1.0"
edition = "2024"

[dependencies]
anyhow.workspace = true
{}"#,
        deps
    );

    let router_dir = root.join("common/router");
    fs::create_dir_all(&router_dir)?;
    fs::write(router_dir.join("Cargo.toml"), cargo_toml_content)?;

    // 2. Write common/router/src/lib.rs.
    let mut match_arms = String::new();
    for sol in &solutions {
        let crate_ident = format!("aoc_{}_{}", sol.year, sol.day);
        if sol.has_part_1 {
            match_arms.push_str(&format!(
                "        ({}, {}, 1) => Some(Box::new({}::part_1)),\n",
                sol.year, sol.day, crate_ident
            ));
        }
        if sol.has_part_2 {
            match_arms.push_str(&format!(
                "        ({}, {}, 2) => Some(Box::new({}::part_2)),\n",
                sol.year, sol.day, crate_ident
            ));
        }
    }

    let lib_rs_content = format!(
        r#"// This file is automatically generated by cargo xtask. Do not edit manually.

use std::fmt::Display;

use anyhow::Result;

pub type Solution = dyn Fn(&str) -> Result<Box<dyn Display>>;

pub fn map_to_solution(year: u16, day: u8, part: u8) -> Option<Box<Solution>> {{
    match (year, day, part) {{
{}        _ => None,
    }}
}}
"#,
        match_arms
    );

    let src_dir = router_dir.join("src");
    fs::create_dir_all(&src_dir)?;
    fs::write(src_dir.join("lib.rs"), lib_rs_content)?;

    println!(
        "Successfully synchronised {} solution(s) in common/router",
        solutions.len()
    );
    Ok(())
}
