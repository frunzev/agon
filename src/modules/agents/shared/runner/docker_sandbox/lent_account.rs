use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use thiserror::Error;

const LARGEST_LOGIN: usize = 64 * 1024;
const LONGEST_STEP: TimeDelta = TimeDelta::hours(24);
const SHORTEST_USE: TimeDelta = TimeDelta::minutes(10);
const LONGEST_UNKNOWN_USE: TimeDelta = TimeDelta::days(7);
const TOKENS: &str = "tokens";
const ID_TOKEN: &str = "id_token";
const ACCESS_TOKEN: &str = "access_token";
const REFRESH_TOKEN: &str = "refresh_token";
const TOKEN_NAMES: [&str; 3] = [ID_TOKEN, ACCESS_TOKEN, REFRESH_TOKEN];
const ACCOUNT: &str = "account_id";
const MODE: &str = "auth_mode";
const RENEWED_AT: &str = "last_refresh";
const ENDS_AT: &str = "exp";
const TOKEN_PART_SEPARATOR: char = '.';

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum AccountProblem {
    #[error("the login has no usable size")]
    UnusableSize,
    #[error("the login cannot be read")]
    Unreadable,
    #[error("the login has no {0}")]
    TokenMissing(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountState {
    Lasting,
    EndingSoon,
    Ended,
}

pub fn check_account(text: &str) -> Result<String, AccountProblem> {
    Ok(read_account(text)?.to_string())
}

pub fn lend_account(text: &str) -> Result<String, AccountProblem> {
    let account = read_account(text)?;
    let tokens = &account[TOKENS];
    let lent = json!({
        MODE: account[MODE],
        TOKENS: {
            ID_TOKEN: tokens[ID_TOKEN],
            ACCESS_TOKEN: tokens[ACCESS_TOKEN],
            REFRESH_TOKEN: "",
            ACCOUNT: tokens[ACCOUNT],
        },
        RENEWED_AT: account[RENEWED_AT],
    });
    Ok(lent.to_string())
}

pub fn read_account_state(
    text: &str,
    now: DateTime<Utc>,
) -> Result<AccountState, AccountProblem> {
    let account = read_account(text)?;
    let access_token = account[TOKENS][ACCESS_TOKEN].as_str();
    let ending = access_token.and_then(read_ending);
    let Some(ending) = ending else {
        let renewal = read_moment(&account[RENEWED_AT]);
        let is_recent = renewal.is_some_and(|renewed_at| {
            (now - renewed_at).abs() < LONGEST_UNKNOWN_USE
        });
        return Ok(if is_recent {
            AccountState::Lasting
        } else {
            AccountState::EndingSoon
        });
    };
    let rest = ending - now;
    Ok(if rest > LONGEST_STEP {
        AccountState::Lasting
    } else if rest > SHORTEST_USE {
        AccountState::EndingSoon
    } else {
        AccountState::Ended
    })
}

fn read_account(text: &str) -> Result<Value, AccountProblem> {
    if text.is_empty() || text.len() > LARGEST_LOGIN {
        return Err(AccountProblem::UnusableSize);
    }
    let account: Value =
        serde_json::from_str(text).map_err(|_| AccountProblem::Unreadable)?;
    for name in TOKEN_NAMES {
        let token = account[TOKENS][name].as_str();
        if token.is_none_or(str::is_empty) {
            return Err(AccountProblem::TokenMissing(name));
        }
    }
    Ok(account)
}

fn read_ending(token: &str) -> Option<DateTime<Utc>> {
    let claims = token.split(TOKEN_PART_SEPARATOR).nth(1)?;
    let claims = URL_SAFE_NO_PAD.decode(claims).ok()?;
    let claims: Value = serde_json::from_slice(&claims).ok()?;
    DateTime::from_timestamp(claims[ENDS_AT].as_i64()?, 0)
}

fn read_moment(written: &Value) -> Option<DateTime<Utc>> {
    let moment = DateTime::parse_from_rfc3339(written.as_str()?).ok()?;
    Some(moment.to_utc())
}
