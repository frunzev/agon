use proptest::prelude::*;
use proptest::sample::select;
use serde_json::{Value, json};

use crate::support::requirements::agent_choice_names::{
    AgentProgram, find_agent_program,
};

const FIRST_NUMBER: u64 = 1;
const NAME_SEPARATOR: char = ' ';

#[derive(Clone, Debug)]
pub struct NamedSubscription {
    pub program: &'static AgentProgram,
    pub number: u64,
}

impl NamedSubscription {
    pub fn describe(&self) -> Value {
        let mut described = json!({ "agent": self.program.kind });
        if self.number != FIRST_NUMBER {
            described["subscription"] = json!(self.number);
        }
        described
    }

    pub fn describe_doer(&self) -> Value {
        let mut doer = self.describe();
        doer["kind"] = json!("one_agent");
        doer
    }

    pub fn account(&self) -> String {
        format!("{}-account-{}", self.program.program, self.number)
    }
}

pub fn read_name(name: &str) -> Result<NamedSubscription, String> {
    if let Some((label, last_word)) = name.rsplit_once(NAME_SEPARATOR)
        && let Ok(number) = last_word.parse::<u64>()
    {
        return Ok(NamedSubscription {
            program: find_agent_program(label)?,
            number,
        });
    }
    Ok(NamedSubscription {
        program: find_agent_program(name)?,
        number: FIRST_NUMBER,
    })
}

proptest! {
    #[test]
    fn test_read_name_property_a_number_names_one_subscription(
        label in select(vec!["Claude Code", "Codex", "Gemini CLI"]),
        number in 2_u64..1000,
    ) {
        let numbered = read_name(&format!("{label} {number}"));
        let plain = read_name(label);

        let numbered = numbered.map_err(TestCaseError::fail)?;
        let plain = plain.map_err(TestCaseError::fail)?;
        prop_assert_eq!(numbered.number, number);
        prop_assert_eq!(plain.number, FIRST_NUMBER);
        prop_assert_eq!(numbered.program.label, plain.program.label);
        prop_assert_ne!(numbered.account(), plain.account());
        prop_assert!(plain.describe()["subscription"].is_null());
        prop_assert_eq!(&numbered.describe()["subscription"], number);
    }
}
