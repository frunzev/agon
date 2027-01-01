use agon_modules::agents::{
    AgentKind, ExtraSubscriptionNumber, KeptLogin, LoginForm, LoginOwner,
    is_builder_sandbox, is_run_sandbox,
};
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;

pub fn any_owner() -> impl Strategy<Value = LoginOwner> {
    let agents = vec![AgentKind::ClaudeCode, AgentKind::Codex];
    (select(agents), option::of(2_u32..500)).prop_map(|(agent, number)| {
        let subscription = number
            .and_then(|number| ExtraSubscriptionNumber::try_from(number).ok());
        LoginOwner {
            agent,
            subscription,
        }
    })
}

fn any_login() -> impl Strategy<Value = KeptLogin> {
    let forms = vec![LoginForm::Token, LoginForm::ApiKey, LoginForm::Account];
    (any_owner(), select(forms), any::<u64>()).prop_map(
        |(owner, form, kept_at)| KeptLogin {
            owner,
            form,
            kept_at,
        },
    )
}

proptest! {
    #[test]
    fn test_read_name_property_a_login_is_found_again_by_its_name(
        login in any_login(),
    ) {
        let name = login.sandbox_name();

        prop_assert_eq!(KeptLogin::read_name(&name), Some(login));
        prop_assert!(!is_run_sandbox(&name));
        prop_assert!(!is_builder_sandbox(&name));
    }

    #[test]
    fn test_read_name_property_only_exact_names_are_logins(
        login in any_login(),
        extra in "[.a-z0-9 ]{1,6}",
        is_in_front in any::<bool>(),
    ) {
        let name = login.sandbox_name();
        let changed_name = if is_in_front {
            format!("{extra}{name}")
        } else {
            format!("{name}{extra}")
        };

        let found = KeptLogin::read_name(&changed_name);

        let has_own_name = found
            .is_none_or(|found| found.sandbox_name() == changed_name);
        prop_assert!(has_own_name);
        prop_assert_ne!(found, Some(login));
    }

    #[test]
    fn test_read_name_property_any_text_is_safe(name in any::<String>()) {
        let found = KeptLogin::read_name(&name);

        let has_own_name =
            found.is_none_or(|found| found.sandbox_name() == name);
        prop_assert!(has_own_name);
    }
}
