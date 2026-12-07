use std::{result::Result::Ok as StdOk, str::FromStr, sync::LazyLock};

use anyhow::anyhow;
use fancy_regex::{Error, Regex};
use itertools::Itertools;

static EXACT_RGX: LazyLock<Result<Regex, Error>> =
    LazyLock::new(|| Regex::new(r"([A-Z]+) is at (\d+),(\d+)"));
static FROM_RGX: LazyLock<Result<Regex, Error>> =
    LazyLock::new(|| Regex::new(r"([A-Z]+) is ([\-\+0-9]+),([\-\+0-9]+) from ([A-Z]+)"));
static BETWEEN_RGX: LazyLock<Result<Regex, Error>> =
    LazyLock::new(|| Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)"));

#[derive(Clone, PartialEq)]
pub enum RawLocation {
    Exact(String, (isize, isize)),
    From(String, (isize, isize), String),
    Between(String, String, String),
}

impl FromStr for RawLocation {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if LazyLock::force(&EXACT_RGX).is_err() {
            EXACT_RGX.clone()?;
        } else if let StdOk(rgx) = LazyLock::force(&EXACT_RGX)
            && let StdOk(Some(groups)) = rgx.captures(s)
        {
            if let Some((_, Some(name), Some(raw_x), Some(raw_y))) = groups.iter().collect_tuple()
                && let StdOk(x) = raw_x.as_str().parse::<isize>()
                && let StdOk(y) = raw_y.as_str().parse::<isize>()
            {
                return Ok(RawLocation::Exact(name.as_str().to_owned(), (x, y)));
            } else {
                return Err(anyhow!("invalid match; input {s}, regex {rgx}"));
            }
        }

        if LazyLock::force(&FROM_RGX).is_err() {
            FROM_RGX.clone()?;
        } else if let StdOk(rgx) = LazyLock::force(&FROM_RGX)
            && let StdOk(Some(groups)) = rgx.captures(s)
        {
            if let Some((_, Some(name), Some(raw_x), Some(raw_y), Some(other_name))) =
                groups.iter().collect_tuple()
                && let StdOk(x) = raw_x.as_str().parse::<isize>()
                && let StdOk(y) = raw_y.as_str().parse::<isize>()
            {
                return Ok(RawLocation::From(
                    name.as_str().to_owned(),
                    (x, y),
                    other_name.as_str().to_owned(),
                ));
            } else {
                return Err(anyhow!("invalid match; input {s}, regex {rgx}"));
            }
        }

        if LazyLock::force(&BETWEEN_RGX).is_err() {
            BETWEEN_RGX.clone()?;
        } else if let StdOk(rgx) = LazyLock::force(&BETWEEN_RGX)
            && let StdOk(Some(groups)) = rgx.captures(s)
        {
            if let Some((_, Some(name), Some(from_name), Some(to_name))) =
                groups.iter().collect_tuple()
            {
                return Ok(RawLocation::Between(
                    name.as_str().to_owned(),
                    from_name.as_str().to_owned(),
                    to_name.as_str().to_owned(),
                ));
            } else {
                return Err(anyhow!("invalid match; input {s}, regex {rgx}"));
            }
        }

        Err(anyhow!("unknown location: {s}"))
    }
}
