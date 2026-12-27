use std::collections::BTreeMap;
use std::path::PathBuf;

use orchestration_core::device::DeviceRole;
use thiserror::Error;

pub const SETUP_ROLES: [DeviceRole; 3] = [
    DeviceRole::Client,
    DeviceRole::Runner,
    DeviceRole::ClientAndRunner,
];
const CONFIGURATION_FLAG: &str = "--configuration";
const ROLE_FLAG: &str = "--role";
const NAME_FLAG: &str = "--name";
const CODE_FLAG: &str = "--code";
const SERVER_ADDRESS_FLAG: &str = "--server-address";
const KNOWN_FLAGS: [&str; 5] = [
    CONFIGURATION_FLAG,
    ROLE_FLAG,
    NAME_FLAG,
    CODE_FLAG,
    SERVER_ADDRESS_FLAG,
];

type OptionValues<'arguments> = BTreeMap<&'static str, &'arguments str>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupArguments {
    pub configuration_path: PathBuf,
    pub role: DeviceRole,
    pub device_name: String,
    pub code: String,
    pub server_address: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum SetupArgumentProblem {
    #[error(
        "the role {0} is unknown: choose Client, Runner or \
         \"Client and runner\""
    )]
    UnknownRole(String),
    #[error("{0} is not a setup option")]
    UnknownOption(String),
    #[error("{0} needs a value")]
    MissingValue(String),
    #[error("{0} is given twice")]
    RepeatedOption(String),
    #[error("{0} is required")]
    MissingOption(&'static str),
}

#[must_use]
pub fn describe_setup_role(role: DeviceRole) -> &'static str {
    match role {
        DeviceRole::Client => "Client",
        DeviceRole::Runner => "Runner",
        DeviceRole::ClientAndRunner => "Client and runner",
    }
}

pub fn parse_setup_role(
    role_word: &str,
) -> Result<DeviceRole, SetupArgumentProblem> {
    for role in SETUP_ROLES {
        if describe_setup_role(role) == role_word {
            return Ok(role);
        }
    }
    Err(SetupArgumentProblem::UnknownRole(role_word.to_owned()))
}

pub fn parse_setup_arguments(
    arguments: &[String],
) -> Result<SetupArguments, SetupArgumentProblem> {
    let options = read_option_values(arguments)?;
    let role = parse_setup_role(require_option(&options, ROLE_FLAG)?)?;
    let configuration_path = require_option(&options, CONFIGURATION_FLAG)?;
    let server_address = options.get(SERVER_ADDRESS_FLAG);

    Ok(SetupArguments {
        configuration_path: PathBuf::from(configuration_path),
        role,
        device_name: require_option(&options, NAME_FLAG)?.to_owned(),
        code: require_option(&options, CODE_FLAG)?.to_owned(),
        server_address: server_address.map(|address| (*address).to_owned()),
    })
}

fn read_option_values(
    arguments: &[String],
) -> Result<OptionValues<'_>, SetupArgumentProblem> {
    let mut options = OptionValues::new();
    let mut remaining = arguments.iter();
    while let Some(flag) = remaining.next() {
        let known_flag = find_known_flag(flag)?;
        let Some(option_value) = remaining.next() else {
            return Err(SetupArgumentProblem::MissingValue(flag.clone()));
        };
        let earlier = options.insert(known_flag, option_value.as_str());
        if earlier.is_some() {
            return Err(SetupArgumentProblem::RepeatedOption(flag.clone()));
        }
    }
    Ok(options)
}

fn find_known_flag(flag: &str) -> Result<&'static str, SetupArgumentProblem> {
    for known_flag in KNOWN_FLAGS {
        if known_flag == flag {
            return Ok(known_flag);
        }
    }
    Err(SetupArgumentProblem::UnknownOption(flag.to_owned()))
}

fn require_option<'arguments>(
    options: &OptionValues<'arguments>,
    flag: &'static str,
) -> Result<&'arguments str, SetupArgumentProblem> {
    let option_value = options.get(flag).copied();
    option_value.ok_or(SetupArgumentProblem::MissingOption(flag))
}
