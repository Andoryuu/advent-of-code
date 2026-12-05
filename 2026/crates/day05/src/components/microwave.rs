use std::iter::Sum;

use anyhow::{Ok, Result, anyhow};

use crate::components::Button;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Microwave {
    state: usize,
}

impl Sum<Microwave> for usize {
    fn sum<I: Iterator<Item = Microwave>>(iter: I) -> Self {
        iter.map(|m| m.state).sum()
    }
}

impl Microwave {
    pub fn new() -> Self {
        Microwave { state: 0 }
    }

    pub fn try_apply(&self, button: Button) -> Result<Self> {
        if let Some(new_state) = match button {
            Button::Number(x) => self.state.checked_mul(10).and_then(|s| s.checked_add(x)),
            Button::Multiply(x) => self.state.checked_mul(x),
            Button::Divide(x) => self.state.checked_div(x),
            Button::Substitute { from, to } => self
                .state
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse::<usize>()
                .ok(),
            Button::Octal => format!("{:o}", self.state).parse::<usize>().ok(),
            Button::Backspace => self.state.checked_div(10),
        } {
            Ok(Microwave {
                state: if new_state == 0 || new_state.ilog10() < 4 {
                    new_state
                } else {
                    self.state
                },
            })
        } else {
            Err(anyhow!(
                "invalid operation; state: {self:?}, button: {button:?}"
            ))
        }
    }
}
