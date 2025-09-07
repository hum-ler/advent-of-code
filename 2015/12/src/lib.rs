use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashMap;

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<i32> {
        Json::try_from(input)?.sum()
    }

    pub(super) fn part_2(input: &str) -> Result<i32> {
        Json::try_from(input)?.sum_without_red_objects()
    }

    /// Subset of JSON types relevant to this puzzle.
    enum Json<'a> {
        /// An integer number (negative values have a '-' in front).
        Number(&'a str),

        /// Plain text (without the surrounding '"').
        Text(&'a str),

        /// A JSON object (key-value pairs). Keys are without the surrounding '"'.
        Object(HashMap<&'a str, Json<'a>>),

        /// A JSON array.
        Array(Vec<Json<'a>>),
    }

    impl<'a> TryFrom<&'a str> for Json<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            match Self::first_char(value) {
                Some('[') => {
                    if !value.ends_with(']') {
                        bail!("Mismatched brackets: {}", value);
                    }

                    let s = value
                        .strip_prefix('[')
                        .and_then(|s| s.strip_suffix(']'))
                        .with_context(|| format!("Cannot strip brackets: {}", value))?;

                    let elements = Self::split_elements(s)
                        .into_iter()
                        .map(Json::try_from)
                        .collect::<Result<Vec<_>>>()?;

                    Ok(Json::Array(elements))
                }
                Some('{') => {
                    if !value.ends_with('}') {
                        bail!("Mismatched parens: {}", value);
                    }

                    let s = value
                        .strip_prefix('{')
                        .and_then(|s| s.strip_suffix('}'))
                        .with_context(|| format!("Cannot strip parens: {}", value))?;

                    let members = Self::split_elements(s)
                        .into_iter()
                        .map(Self::object_member_from_str)
                        .collect::<Result<HashMap<_, _>>>()?;

                    Ok(Json::Object(members))
                }
                Some('-') => Ok(Json::Number(value)),
                Some(digit) if digit.is_ascii_digit() => Ok(Json::Number(value)),
                Some('"') => {
                    if !value.ends_with('"') {
                        bail!("Mismatched quotes: {}", value);
                    }

                    Ok(Json::Text(value.trim_matches('"')))
                }
                _ => Err(anyhow!("Invalid first char: {}", value)),
            }
        }
    }

    impl Json<'_> {
        /// Gets the first char from a string.
        fn first_char(s: &str) -> Option<char> {
            s.chars().next()
        }

        /// Splits the input string into the key-value pair of an object member.
        fn object_member_from_str(s: &'_ str) -> Result<(&'_ str, Json<'_>)> {
            let Some((key, value)) = s.split_once(':') else {
                bail!("Invalid key-value pair: {}", s);
            };

            if !key.starts_with('"') || !key.ends_with('"') {
                bail!("Missing quotes around key: {}", key);
            }

            Ok((key.trim_matches('"'), value.try_into()?))
        }

        /// Splits the input string into substrings delimited by the separator ','.
        fn split_elements(s: &str) -> impl IntoIterator<Item = &str> {
            if s.is_empty() {
                return Vec::new();
            }

            // Split only if the separator is at the root-level.
            let mut separator_indices = Vec::new();
            let mut brackets_nested_level = 0;
            let mut parens_nested_level = 0;
            for (index, char) in s.char_indices() {
                match char {
                    '[' => brackets_nested_level += 1,
                    ']' => brackets_nested_level -= 1,
                    '{' => parens_nested_level += 1,
                    '}' => parens_nested_level -= 1,
                    ',' => {
                        if brackets_nested_level == 0 && parens_nested_level == 0 {
                            separator_indices.push(index);
                        }
                    }
                    _ => {}
                }
            }

            if separator_indices.is_empty() {
                // Only 1 element.
                vec![s]
            } else {
                // Start of string until first separator.
                let mut slices = vec![&s[..separator_indices[0]]];

                // Between separators.
                for window in separator_indices.windows(2) {
                    slices.push(s[window[0]..window[1]].trim_start_matches(','));
                }

                // From last separator until the end of string.
                slices.push(
                    s[separator_indices[separator_indices.len() - 1]..].trim_start_matches(','),
                );

                slices
            }
        }

        /// Sum all numbers within this JSON.
        fn sum(&self) -> Result<i32> {
            match self {
                Self::Number(number) => Ok(number.parse()?),
                Self::Text(_) => Ok(0),
                Self::Object(members) => members.values().map(Json::sum).sum(),
                Self::Array(elements) => elements.iter().map(Json::sum).sum(),
            }
        }

        /// Sum all numbers within this JSON, but ignoring all objects that contain the specific
        /// value "red".
        fn sum_without_red_objects(&self) -> Result<i32> {
            match self {
                Self::Number(number) => Ok(number.parse()?),
                Self::Text(_) => Ok(0),
                Self::Object(members) => {
                    if members
                        .values()
                        .any(|element| matches!(element, Json::Text("red")))
                    {
                        Ok(0)
                    } else {
                        members.values().map(Json::sum_without_red_objects).sum()
                    }
                }
                Self::Array(elements) => elements.iter().map(Json::sum_without_red_objects).sum(),
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("[1,2,3]").unwrap(), 6);
            assert_eq!(part_1(r#"{"a":2,"b":4}"#).unwrap(), 6);
            assert_eq!(part_1("[[[3]]]").unwrap(), 3);
            assert_eq!(part_1(r#"{"a":{"b":4},"c":-1}"#).unwrap(), 3);
            assert_eq!(part_1(r#"{"a":[-1,1]}"#).unwrap(), 0);
            assert_eq!(part_1(r#"[-1,{"a":1}]"#).unwrap(), 0);
            assert_eq!(part_1("[]").unwrap(), 0);
            assert_eq!(part_1("{}").unwrap(), 0);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("[1,2,3]").unwrap(), 6);
            assert_eq!(part_2(r#"[1,{"c":"red","b":2},3]"#).unwrap(), 4);
            assert_eq!(part_2(r#"{"d":"red","e":[1,2,3,4],"f":5}"#).unwrap(), 0);
            assert_eq!(part_2(r#"[1,"red",5]"#).unwrap(), 6);
        }
    }
}
