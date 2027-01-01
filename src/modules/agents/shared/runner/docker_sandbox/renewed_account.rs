use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::Value;
use thiserror::Error;

const LONGEST_CLOCK_LEAD: TimeDelta = TimeDelta::minutes(5);
const LARGEST_LOGIN: usize = 64 * 1024;
const TOKENS: &str = "tokens";
const TOKEN_NAMES: [&str; 3] = ["id_token", "access_token", "refresh_token"];
const OWNED_TOKENS: [&str; 2] = ["id_token", "access_token"];
const RENEWED_AT: &str = "last_refresh";
const API_KEY: &str = "OPENAI_API_KEY";
const ACCOUNT: &str = "account_id";
const OWNER_CLAIM: &str = "https://api.openai.com/auth";
const OWNER_ACCOUNT: &str = "chatgpt_account_id";
const OWNER_PERSON: &str = "chatgpt_user_id";
const SUBJECT: &str = "sub";
const TOKEN_PART_SEPARATOR: char = '.';

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum AccountProblem {
    #[error("the login has no usable size")]
    UnusableSize,
    #[error("the login cannot be read")]
    Unreadable,
    #[error("the login has no {0}")]
    TokenMissing(&'static str),
    #[error("the login names no account")]
    NoOwner,
    #[error("the login belongs to another account")]
    OtherOwner,
    #[error("the login was not renewed just now")]
    NotJustRenewed,
}

#[derive(PartialEq)]
struct TokenOwner {
    account: Value,
    person: Value,
    subject: Value,
}

#[derive(PartialEq)]
struct AccountOwner {
    token_owners: Vec<TokenOwner>,
    account: Value,
    api_key: Value,
}

pub fn check_account(text: &str) -> Result<String, AccountProblem> {
    Ok(read_account(text)?.to_string())
}

pub fn renew_account(
    kept_text: &str,
    returned_text: &str,
    now: DateTime<Utc>,
) -> Result<Option<String>, AccountProblem> {
    let kept = read_account(kept_text)?;
    let returned = read_account(returned_text)?;
    if returned[RENEWED_AT] == kept[RENEWED_AT] {
        return Ok(None);
    }
    if find_owner(&returned)? != find_owner(&kept)? {
        return Err(AccountProblem::OtherOwner);
    }
    let renewed_at = read_renewal(&returned);
    let is_later = renewed_at > read_renewal(&kept);
    let is_from_the_future =
        renewed_at.is_some_and(|moment| moment > now + LONGEST_CLOCK_LEAD);
    if !is_later || is_from_the_future {
        return Err(AccountProblem::NotJustRenewed);
    }

    let mut renewed = kept;
    for name in TOKEN_NAMES {
        renewed[TOKENS][name] = returned[TOKENS][name].clone();
    }
    renewed[RENEWED_AT] = returned[RENEWED_AT].clone();
    Ok(Some(renewed.to_string()))
}

fn read_account(text: &str) -> Result<Value, AccountProblem> {
    if text.is_empty() || text.len() > LARGEST_LOGIN {
        return Err(AccountProblem::UnusableSize);
    }
    let account: Value =
        serde_json::from_str(text).map_err(|_| AccountProblem::Unreadable)?;
    for name in TOKEN_NAMES {
        if !account[TOKENS][name].is_string() {
            return Err(AccountProblem::TokenMissing(name));
        }
    }
    Ok(account)
}

fn find_owner(account: &Value) -> Result<AccountOwner, AccountProblem> {
    let mut token_owners = Vec::new();
    for name in OWNED_TOKENS {
        let token = account[TOKENS][name].as_str().unwrap_or_default();
        token_owners.push(read_token_owner(token)?);
    }
    Ok(AccountOwner {
        token_owners,
        account: account[TOKENS][ACCOUNT].clone(),
        api_key: account[API_KEY].clone(),
    })
}

fn read_token_owner(token: &str) -> Result<TokenOwner, AccountProblem> {
    let described_owner = token
        .split(TOKEN_PART_SEPARATOR)
        .nth(1)
        .ok_or(AccountProblem::NoOwner)?;
    let claims_text = URL_SAFE_NO_PAD
        .decode(described_owner)
        .map_err(|_| AccountProblem::NoOwner)?;
    let claims: Value = serde_json::from_slice(&claims_text)
        .map_err(|_| AccountProblem::NoOwner)?;
    let owner = &claims[OWNER_CLAIM];
    let account = owner[OWNER_ACCOUNT].clone();
    if account.as_str().is_none_or(str::is_empty) {
        return Err(AccountProblem::NoOwner);
    }
    Ok(TokenOwner {
        account,
        person: owner[OWNER_PERSON].clone(),
        subject: claims[SUBJECT].clone(),
    })
}

fn read_renewal(account: &Value) -> Option<DateTime<Utc>> {
    let written = account[RENEWED_AT].as_str()?;
    let renewal = DateTime::parse_from_rfc3339(written).ok()?;
    Some(renewal.to_utc())
}
