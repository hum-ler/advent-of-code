use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::Result;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let passports = input
            .split_terminator("\n\n")
            .map(Passport::from)
            .collect::<Vec<_>>();

        Ok(passports
            .into_iter()
            .filter(Passport::has_all_fields)
            .count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let passports = input
            .split_terminator("\n\n")
            .map(Passport::from)
            .collect::<Vec<_>>();

        Ok(passports.into_iter().filter(Passport::is_valid).count())
    }

    #[derive(Default)]
    struct Passport<'a> {
        byr: Option<&'a str>,
        iyr: Option<&'a str>,
        eyr: Option<&'a str>,
        hgt: Option<&'a str>,
        hcl: Option<&'a str>,
        ecl: Option<&'a str>,
        pid: Option<&'a str>,
        cid: Option<&'a str>,
    }

    impl<'a> From<&'a str> for Passport<'a> {
        fn from(value: &'a str) -> Self {
            let mut passport = Self::default();

            value
                .lines()
                .flat_map(|line| line.split_whitespace())
                .for_each(|token| {
                    if let Some((field, data)) = token.split_once(":") {
                        match field {
                            "byr" => passport.byr = Some(data),
                            "iyr" => passport.iyr = Some(data),
                            "eyr" => passport.eyr = Some(data),
                            "hgt" => passport.hgt = Some(data),
                            "hcl" => passport.hcl = Some(data),
                            "ecl" => passport.ecl = Some(data),
                            "pid" => passport.pid = Some(data),
                            "cid" => passport.cid = Some(data),
                            _ => {}
                        }
                    }
                });

            passport
        }
    }

    impl Passport<'_> {
        fn has_all_fields(&self) -> bool {
            self.byr.is_some()
                && self.iyr.is_some()
                && self.eyr.is_some()
                && self.hgt.is_some()
                && self.hcl.is_some()
                && self.ecl.is_some()
                && self.pid.is_some()
        }

        fn is_valid(&self) -> bool {
            self.byr.is_some_and(Self::valid_byr)
                && self.iyr.is_some_and(Self::valid_iyr)
                && self.eyr.is_some_and(Self::valid_eyr)
                && self.hgt.is_some_and(Self::valid_hgt)
                && self.hcl.is_some_and(Self::valid_hcl)
                && self.ecl.is_some_and(Self::valid_ecl)
                && self.pid.is_some_and(Self::valid_pid)
        }

        fn valid_byr(data: &str) -> bool {
            data.parse::<u32>()
                .is_ok_and(|year| (1920..=2002).contains(&year))
        }

        fn valid_iyr(data: &str) -> bool {
            data.parse::<u32>()
                .is_ok_and(|year| (2010..=2020).contains(&year))
        }

        fn valid_eyr(data: &str) -> bool {
            data.parse::<u32>()
                .is_ok_and(|year| (2020..=2030).contains(&year))
        }

        fn valid_hgt(data: &str) -> bool {
            if data.len() < 2 {
                return false;
            }

            let (number, unit) = data.split_at(data.len() - 2);

            match unit {
                "cm" => number
                    .parse::<u32>()
                    .is_ok_and(|height| (150..=193).contains(&height)),
                "in" => number
                    .parse::<u32>()
                    .is_ok_and(|height| (59..=76).contains(&height)),
                _ => false,
            }
        }

        fn valid_hcl(data: &str) -> bool {
            if data.len() != 7 || !data.starts_with('#') {
                return false;
            }

            u32::from_str_radix(&data[1..], 16).is_ok()
        }

        fn valid_ecl(data: &str) -> bool {
            ["amb", "blu", "brn", "gry", "grn", "hzl", "oth"].contains(&data)
        }

        fn valid_pid(data: &str) -> bool {
            data.len() == 9 && data.parse::<u32>().is_ok()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"ecl:gry pid:860033327 eyr:2020 hcl:#fffffd
byr:1937 iyr:2017 cid:147 hgt:183cm

iyr:2013 ecl:amb cid:350 eyr:2023 pid:028048884
hcl:#cfa07d byr:1929

hcl:#ae17e1 iyr:2013
eyr:2024
ecl:brn pid:760753108 byr:1931
hgt:179cm

hcl:#cfa07d eyr:2025 pid:166559648
iyr:2011 ecl:brn hgt:59in";

            assert_eq!(part_1(input).unwrap(), 2);
        }

        #[test]
        fn example_2_a() {
            let input = r"eyr:1972 cid:100
hcl:#18171d ecl:amb hgt:170 pid:186cm iyr:2018 byr:1926

iyr:2019
hcl:#602927 eyr:1967 hgt:170cm
ecl:grn pid:012533040 byr:1946

hcl:dab227 iyr:2012
ecl:brn hgt:182cm pid:021572410 eyr:2020 byr:1992 cid:277

hgt:59cm ecl:zzz
eyr:2038 hcl:74454a iyr:2023
pid:3556412378 byr:2007";

            assert_eq!(part_2(input).unwrap(), 0);
        }

        #[test]
        fn example_2_b() {
            let input = r"pid:087499704 hgt:74in ecl:grn iyr:2012 eyr:2030 byr:1980
hcl:#623a2f

eyr:2029 ecl:blu cid:129 byr:1989
iyr:2014 pid:896056539 hcl:#a97842 hgt:165cm

hcl:#888785
hgt:164cm byr:2001 iyr:2015 cid:88
pid:545766238 ecl:hzl
eyr:2022

iyr:2010 hgt:158cm hcl:#b6652a ecl:blu byr:1944 eyr:2021 pid:093154719";

            assert_eq!(part_2(input).unwrap(), 4);
        }

        #[test]
        fn test_2_a() {
            assert!(Passport::valid_byr("2002"));
            assert!(!Passport::valid_byr("2003"));
        }

        #[test]
        fn test_2_b() {
            assert!(Passport::valid_hgt("60in"));
            assert!(Passport::valid_hgt("190cm"));
            assert!(!Passport::valid_hgt("190in"));
            assert!(!Passport::valid_hgt("190"));
        }

        #[test]
        fn test_2_c() {
            assert!(Passport::valid_hcl("#123abc"));
            assert!(!Passport::valid_hcl("#123abz"));
            assert!(!Passport::valid_hcl("123abc"));
        }

        #[test]
        fn test_2_d() {
            assert!(Passport::valid_ecl("brn"));
            assert!(!Passport::valid_ecl("wat"));
        }

        #[test]
        fn test_2_e() {
            assert!(Passport::valid_pid("000000001"));
            assert!(!Passport::valid_pid("0123456789"));
        }
    }
}
