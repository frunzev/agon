use orchestration_p2p::surroundings::NetworkReach;
use proptest::prelude::*;

const SAME_NETWORK_TEXT: &str = "same_network_only";
const ANY_NETWORK_TEXT: &str = "any_network";

fn name_of(reach: NetworkReach) -> &'static str {
    match reach {
        NetworkReach::SameNetworkOnly => SAME_NETWORK_TEXT,
        NetworkReach::AnyNetwork => ANY_NETWORK_TEXT,
    }
}

fn any_reach_text() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(SAME_NETWORK_TEXT.to_owned()),
        Just(ANY_NETWORK_TEXT.to_owned()),
        "[a-zA-Z_]{0,24}",
        any::<String>(),
    ]
}

proptest! {
    #[test]
    fn test_network_reach_property_only_its_two_names_are_understood(
        text in any_reach_text(),
    ) {
        let saved_text = serde_json::to_string(&text)?;

        let reach = serde_json::from_str::<NetworkReach>(&saved_text);

        let read_text = reach.as_ref().ok().map(|reach| name_of(*reach));
        let is_known = [SAME_NETWORK_TEXT, ANY_NETWORK_TEXT]
            .contains(&text.as_str());
        prop_assert_eq!(read_text, is_known.then_some(text.as_str()));
        if let Ok(reach) = reach {
            prop_assert_eq!(serde_json::to_string(&reach)?, saved_text);
        }
    }
}
