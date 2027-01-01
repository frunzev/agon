use agon_modules::agents::{
    AccountState, check_account, lend_account, read_account_state,
};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, TimeDelta, Utc};
use proptest::option;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::property_failure::fail;

const NOW: i64 = 1_800_000_000;
const TEN_MINUTES: i64 = 600;
const ONE_DAY: i64 = 86_400;
const SEVEN_DAYS: i64 = 7 * ONE_DAY;

pub fn describe_token(serial: &str, ends_at: Option<i64>) -> String {
    let claims = json!({ "sub": "made-up-person", "exp": ends_at });
    let body = URL_SAFE_NO_PAD.encode(claims.to_string());
    format!("e30.{body}.{serial}")
}

pub fn describe_account(
    serial: &str,
    ends_at: Option<i64>,
    renewed_at: DateTime<Utc>,
) -> Value {
    json!({
        "auth_mode": "chatgpt",
        "OPENAI_API_KEY": format!("key-{serial}"),
        "tokens": {
            "id_token": describe_token(serial, ends_at),
            "access_token": describe_token(serial, ends_at),
            "refresh_token": format!("refresh-{serial}"),
            "account_id": "made-up-account",
        },
        "last_refresh": renewed_at.to_rfc3339(),
    })
}

fn moment(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(NOW + seconds, 0).unwrap_or_default()
}

proptest! {
    #[test]
    fn test_lend_account_property_nothing_lent_can_renew_the_login(
        serial in "[a-z0-9]{12,24}",
        extra_field in "[a-z]{3,12}",
        lasts_for in -ONE_DAY..SEVEN_DAYS,
    ) {
        let secret = format!("secret-{serial}");
        let mut kept =
            describe_account(&serial, Some(NOW + lasts_for), moment(0));
        kept[&extra_field] = json!(secret);
        kept["tokens"][&extra_field] = json!(secret);

        let lent = lend_account(&kept.to_string()).map_err(fail)?;

        for withheld in ["key-", "refresh-", "secret-"] {
            let withheld = format!("{withheld}{serial}");
            prop_assert!(!lent.contains(&withheld));
        }
        let lent: Value = serde_json::from_str(&lent).map_err(fail)?;
        prop_assert_eq!(&lent["tokens"]["refresh_token"], "");
        for name in ["id_token", "access_token", "account_id"] {
            prop_assert_eq!(&lent["tokens"][name], &kept["tokens"][name]);
        }
        prop_assert_eq!(&lent["auth_mode"], &kept["auth_mode"]);
        prop_assert_eq!(&lent["last_refresh"], &kept["last_refresh"]);
    }

    #[test]
    fn test_read_account_state_property_the_end_of_the_token_decides(
        lasts_for in -ONE_DAY..2 * ONE_DAY,
        renewed_before in 0..2 * SEVEN_DAYS,
    ) {
        let ends_at = Some(NOW + lasts_for);
        let account = describe_account("a", ends_at, moment(-renewed_before));

        let state = read_account_state(&account.to_string(), moment(0))
            .map_err(fail)?;

        let expected = if lasts_for > ONE_DAY {
            AccountState::Lasting
        } else if lasts_for > TEN_MINUTES {
            AccountState::EndingSoon
        } else {
            AccountState::Ended
        };
        prop_assert_eq!(state, expected);
    }

    #[test]
    fn test_read_account_state_property_an_unknown_end_is_renewed_weekly(
        token in option::of("[a-zA-Z0-9.]{1,40}"),
        renewed_after in -2 * SEVEN_DAYS..2 * SEVEN_DAYS,
    ) {
        let mut account =
            describe_account("a", None, moment(renewed_after));
        if let Some(token) = token {
            account["tokens"]["access_token"] = json!(token);
        }

        let state = read_account_state(&account.to_string(), moment(0))
            .map_err(fail)?;

        let week = TimeDelta::seconds(SEVEN_DAYS);
        let is_recent = TimeDelta::seconds(renewed_after).abs() < week;
        let expected = if is_recent {
            AccountState::Lasting
        } else {
            AccountState::EndingSoon
        };
        prop_assert_eq!(state, expected);
    }

    #[test]
    fn test_check_account_property_damaged_logins_are_refused(
        name in prop::sample::select(
            vec!["id_token", "access_token", "refresh_token"],
        ),
        damage in prop::sample::select(
            vec![Value::Null, json!(""), json!(7), json!({})],
        ),
        noise in any::<String>(),
    ) {
        let mut account = describe_account("a", Some(NOW), moment(0));
        prop_assert!(check_account(&account.to_string()).is_ok());

        account["tokens"][name] = damage;

        for damaged in [account.to_string(), noise] {
            prop_assert!(check_account(&damaged).is_err());
            prop_assert!(lend_account(&damaged).is_err());
            prop_assert!(read_account_state(&damaged, moment(0)).is_err());
        }
    }
}
