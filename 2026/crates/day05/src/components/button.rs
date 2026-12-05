use std::sync::LazyLock;
use std::{result::Result::Ok as StdOk, str::FromStr};

use anyhow::{Ok, Result, anyhow};
use fancy_regex::{Error, Regex};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Button {
    Number(usize),
    Multiply(usize),
    Divide(usize),
    Substitute { from: usize, to: usize },
    Octal,
    Backspace,
}

static SUBSTITUTE_RGX: LazyLock<Result<Regex, Error>> =
    LazyLock::new(|| Regex::new(r"\[(\d+)->(\d+)\]"));
static MULTIPLY_RGX: LazyLock<Result<Regex, Error>> = LazyLock::new(|| Regex::new(r"\[\*(\d+)\]"));
static DIVIDE_RGX: LazyLock<Result<Regex, Error>> = LazyLock::new(|| Regex::new(r"\[/(\d+)\]"));
static NUMBER_RGX: LazyLock<Result<Regex, Error>> = LazyLock::new(|| Regex::new(r"\[(\d+)\]"));

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value == "[bksp]" {
            return Ok(Button::Backspace);
        }

        if value == "[oct]" {
            return Ok(Button::Octal);
        }

        if LazyLock::force(&SUBSTITUTE_RGX).is_err() {
            SUBSTITUTE_RGX.clone()?;
        } else if let StdOk(substitute_rgx) = LazyLock::force(&SUBSTITUTE_RGX)
            && let Some(res) = double_match(value, substitute_rgx)
        {
            let (from, to) = res?;
            return Ok(Button::Substitute { from, to });
        }

        if LazyLock::force(&MULTIPLY_RGX).is_err() {
            MULTIPLY_RGX.clone()?;
        } else if let StdOk(multiply_rgx) = LazyLock::force(&MULTIPLY_RGX)
            && let Some(res) = single_match(value, multiply_rgx)
        {
            return Ok(Button::Multiply(res?));
        }

        if LazyLock::force(&DIVIDE_RGX).is_err() {
            DIVIDE_RGX.clone()?;
        } else if let StdOk(divide_rgx) = LazyLock::force(&DIVIDE_RGX)
            && let Some(res) = single_match(value, divide_rgx)
        {
            return Ok(Button::Divide(res?));
        }

        if LazyLock::force(&NUMBER_RGX).is_err() {
            NUMBER_RGX.clone()?;
        } else if let StdOk(number_rgx) = LazyLock::force(&NUMBER_RGX)
            && let Some(res) = single_match(value, number_rgx)
        {
            return Ok(Button::Number(res?));
        }

        Err(anyhow!("unknown button: {value}"))
    }
}

fn single_match(input: &str, rgx: &Regex) -> Option<Result<usize>> {
    if let StdOk(matches) = rgx.captures(input)
        && let Some(groups) = matches
    {
        if let Some(raw_value) = groups.get(1)
            && let StdOk(value) = raw_value.as_str().parse::<usize>()
        {
            return Some(Ok(value));
        } else {
            return Some(Err(anyhow!("invalid match; input: {input}, regex: {rgx}")));
        }
    }

    None
}

fn double_match(input: &str, rgx: &Regex) -> Option<Result<(usize, usize)>> {
    if let StdOk(matches) = rgx.captures(input)
        && let Some(groups) = matches
    {
        if let Some(raw_first) = groups.get(1)
            && let Some(raw_second) = groups.get(2)
            && let StdOk(first) = raw_first.as_str().parse::<usize>()
            && let StdOk(second) = raw_second.as_str().parse::<usize>()
        {
            return Some(Ok((first, second)));
        } else {
            return Some(Err(anyhow!("invalid match; input: {input}, regex: {rgx}")));
        }
    }

    None
}
