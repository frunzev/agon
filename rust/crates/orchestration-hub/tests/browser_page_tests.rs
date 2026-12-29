use orchestration_hub::browser_pages::list_page_openings;
use orchestration_hub::keep_awake_command::OperatingSystem;
use proptest::prelude::*;
use proptest::sample::select;

const MAC_BROWSER_OPTION: &str = "-b";
const KNOWN_PROGRAMS: [&str; 3] = ["open", "xdg-open", "rundll32.exe"];

fn any_system() -> impl Strategy<Value = OperatingSystem> {
    select(vec![
        OperatingSystem::MacOs,
        OperatingSystem::Linux,
        OperatingSystem::Windows,
    ])
}

proptest! {
    #[test]
    fn test_list_page_openings_property_every_system_has_a_way(
        system in any_system(),
    ) {
        let openings = list_page_openings(system);

        prop_assert!(!openings.is_empty());
        for opening in openings {
            prop_assert!(KNOWN_PROGRAMS.contains(&opening.program));
        }
    }

    #[test]
    fn test_list_page_openings_property_a_mac_page_never_picks_its_program(
        _case in any::<u8>(),
    ) {
        for opening in list_page_openings(OperatingSystem::MacOs) {
            let [option, browser] = opening.options.as_slice() else {
                return Err(TestCaseError::fail("no browser is named"));
            };
            prop_assert_eq!(*option, MAC_BROWSER_OPTION);
            prop_assert!(browser.starts_with("com."));
        }
    }
}
