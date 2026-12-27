use chrono::{DateTime, TimeDelta, Utc};
use orchestration_core::takeover_question::TakeoverQuestion;
use proptest::collection::vec;
use proptest::prelude::*;

const MOST_STEPS: usize = 12;
const MOST_SECONDS: i64 = 1_000_000;

#[derive(Clone, Copy, Debug)]
enum Step {
    Ask(DateTime<Utc>),
    Confirm,
    Withdraw,
}

fn moment() -> impl Strategy<Value = DateTime<Utc>> {
    (0..MOST_SECONDS).prop_map(|seconds| {
        DateTime::<Utc>::UNIX_EPOCH + TimeDelta::seconds(seconds)
    })
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        moment().prop_map(Step::Ask),
        Just(Step::Confirm),
        Just(Step::Withdraw),
    ]
}

fn follow(steps: &[Step]) -> TakeoverQuestion {
    let mut question = TakeoverQuestion::default();
    for step in steps {
        question = match step {
            Step::Ask(copy_saved_at) => question.ask(*copy_saved_at),
            Step::Confirm => question.confirm().unwrap_or(question),
            Step::Withdraw => TakeoverQuestion::default(),
        };
    }
    question
}

proptest! {
    #[test]
    fn test_confirm_property_nothing_is_confirmed_before_it_was_asked(
        steps in vec(step(), 0..MOST_STEPS),
    ) {
        let question = follow(&steps);
        let is_asked = question.copy_saved_at().is_some();

        let confirmed = question.confirm();

        prop_assert_eq!(confirmed.is_some(), is_asked);
        if let Some(confirmed) = confirmed {
            prop_assert!(confirmed.is_confirmed());
        }
    }

    #[test]
    fn test_ask_property_an_answer_is_kept_while_the_question_stands(
        steps in vec(step(), 0..MOST_STEPS),
        first in moment(),
        later in vec(moment(), 1..MOST_STEPS),
    ) {
        let asked = follow(&steps).ask(first);
        let mut answered = asked.confirm().unwrap_or(asked);

        for copy_saved_at in later {
            answered = answered.ask(copy_saved_at);
            prop_assert!(answered.is_confirmed());
            prop_assert_eq!(answered.copy_saved_at(), Some(copy_saved_at));
        }
    }

    #[test]
    fn test_ask_property_a_new_question_waits_for_a_new_answer(
        steps in vec(step(), 0..MOST_STEPS),
        copy_saved_at in moment(),
    ) {
        let mut withdrawn = steps;
        withdrawn.push(Step::Confirm);
        withdrawn.push(Step::Withdraw);

        let asked = follow(&withdrawn).ask(copy_saved_at);

        prop_assert!(!asked.is_confirmed());
        prop_assert_eq!(asked.copy_saved_at(), Some(copy_saved_at));
    }

    #[test]
    fn test_is_confirmed_property_only_an_answer_confirms(
        moments in vec(moment(), 0..MOST_STEPS),
    ) {
        let steps: Vec<Step> = moments.into_iter().map(Step::Ask).collect();

        prop_assert!(!follow(&steps).is_confirmed());
    }
}
