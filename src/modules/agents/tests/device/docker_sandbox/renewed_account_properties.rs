use agon_modules::agents::{AccountProblem, check_account, renew_account};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, TimeDelta, Utc};
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::property_failure::fail;

const FIRST_MOMENT: i64 = 1_800_000_000;
const RENEWAL_SECONDS: i64 = 3600;
const ALLOWED_LEAD_SECONDS: i64 = 300;

fn moment(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(FIRST_MOMENT + seconds, 0).unwrap_or_default()
}

fn describe_token(account: &str, person: &str, serial: u32) -> String {
    let claims = json!({
        "sub": person,
        "serial": serial,
        "https://api.openai.com/auth": {
            "chatgpt_account_id": account,
            "chatgpt_user_id": person,
        },
    });
    let body = URL_SAFE_NO_PAD.encode(claims.to_string());
    format!("e30.{body}.made-up")
}

fn describe_account(
    account: &str,
    person: &str,
    serial: u32,
    renewed_at: DateTime<Utc>,
) -> Value {
    let token = describe_token(account, person, serial);
    json!({
        "OPENAI_API_KEY": null,
        "tokens": {
            "id_token": token,
            "access_token": token,
            "refresh_token": format!("made-up-{serial}"),
            "account_id": account,
        },
        "last_refresh": renewed_at.to_rfc3339(),
    })
}

fn any_name() -> impl Strategy<Value = String> {
    "[a-z0-9-]{1,16}"
}

proptest! {
    #[test]
    fn test_renew_account_property_only_the_tokens_of_a_renewal_are_taken(
        account in any_name(),
        person in any_name(),
        extra_field in "[a-z]{3,12}",
        extra_text in any_name(),
    ) {
        let kept = describe_account(&account, &person, 1, moment(0));
        let renewed_at = moment(RENEWAL_SECONDS);
        let mut returned = describe_account(&account, &person, 2, renewed_at);
        returned[&extra_field] = json!(extra_text);
        returned["tokens"][&extra_field] = json!(extra_text);

        let renewed = renew_account(
            &kept.to_string(),
            &returned.to_string(),
            renewed_at,
        ).map_err(fail)?;

        let expected = describe_account(&account, &person, 2, renewed_at);
        prop_assert_eq!(renewed, Some(expected.to_string()));
    }

    #[test]
    fn test_renew_account_property_another_owner_never_replaces_the_login(
        account in any_name(),
        person in any_name(),
        other_name in any_name(),
        is_other_person in any::<bool>(),
    ) {
        let changed_name = if is_other_person { &person } else { &account };
        prop_assume!(*changed_name != other_name);
        let kept = describe_account(&account, &person, 1, moment(0));
        let renewed_at = moment(RENEWAL_SECONDS);
        let returned = if is_other_person {
            describe_account(&account, &other_name, 2, renewed_at)
        } else {
            describe_account(&other_name, &person, 2, renewed_at)
        };

        let renewed = renew_account(
            &kept.to_string(),
            &returned.to_string(),
            renewed_at,
        );

        prop_assert_eq!(renewed, Err(AccountProblem::OtherOwner));
    }

    #[test]
    fn test_renew_account_property_only_a_renewal_of_this_run_counts(
        account in any_name(),
        renewed_after in -RENEWAL_SECONDS..2 * RENEWAL_SECONDS,
    ) {
        let kept = describe_account(&account, &account, 1, moment(0));
        let renewed_at = moment(renewed_after);
        let returned = describe_account(&account, &account, 2, renewed_at);
        let now = moment(RENEWAL_SECONDS);

        let renewed =
            renew_account(&kept.to_string(), &returned.to_string(), now);

        let latest = now + TimeDelta::seconds(ALLOWED_LEAD_SECONDS);
        let expected = if renewed_after == 0 {
            Ok(None)
        } else if renewed_after < 0 || renewed_at > latest {
            Err(AccountProblem::NotJustRenewed)
        } else {
            Ok(Some(returned.to_string()))
        };
        prop_assert_eq!(renewed, expected);
    }

    #[test]
    fn test_renew_account_property_damaged_logins_are_refused_safely(
        account in any_name(),
        returned in prop_oneof![
            any::<String>(),
            Just("{}".to_owned()),
            Just("{\"tokens\":{\"id_token\":\"a\"}}".to_owned()),
        ],
    ) {
        let kept = describe_account(&account, &account, 1, moment(0));

        let renewed =
            renew_account(&kept.to_string(), &returned, moment(0));

        prop_assert!(renewed.is_err());
        prop_assert!(check_account(&returned).is_err());
        prop_assert!(check_account(&kept.to_string()).is_ok());
    }
}
