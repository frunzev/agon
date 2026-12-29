use orchestration_core::repository_address::{
    AddressProblem, parse_repository_address,
};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::repository_and_run_properties::address_strategies::{
    host_label, path_part,
};

const MAXIMUM_LABELS: usize = 4;
const MAXIMUM_EDGE_HYPHENS: usize = 3;
const HYPHEN: &str = "-";
const ANY_LABEL_TEXT: &str = "[A-Za-z0-9-]{1,8}";

fn invalid_host(host: &str) -> Result<String, AddressProblem> {
    Err(AddressProblem::InvalidHost {
        host: host.to_owned(),
    })
}

#[derive(Clone, Debug)]
struct HostWithHyphens {
    labels: Vec<String>,
    position: usize,
    hyphens: String,
}

type HostWithHyphensParts = (Vec<String>, Index, usize);

fn assemble_host_with_hyphens(parts: HostWithHyphensParts) -> HostWithHyphens {
    let (labels, tainted_position, hyphen_count) = parts;
    let position = tainted_position.index(labels.len());
    HostWithHyphens {
        labels,
        position,
        hyphens: HYPHEN.repeat(hyphen_count),
    }
}

fn host_with_hyphens() -> impl Strategy<Value = HostWithHyphens> {
    (
        vec(host_label(), 2..MAXIMUM_LABELS),
        any::<Index>(),
        1..=MAXIMUM_EDGE_HYPHENS,
    )
        .prop_map(assemble_host_with_hyphens)
}

fn join_with_tainted_label(
    host: &HostWithHyphens,
    tainted_label: String,
) -> String {
    let mut tainted_labels = host.labels.clone();
    tainted_labels[host.position] = tainted_label;
    tainted_labels.join(".")
}

fn parse_at_host(
    host: &str,
    owner: &str,
    repository: &str,
) -> Result<String, AddressProblem> {
    let address = format!("{host}/{owner}/{repository}");
    parse_repository_address(&address)
}

fn follows_dns_label_rule(label: &str) -> bool {
    let starts_with_alphanumeric =
        label.starts_with(|character: char| character.is_ascii_alphanumeric());
    let ends_with_alphanumeric =
        label.ends_with(|character: char| character.is_ascii_alphanumeric());
    let has_only_label_characters = label.chars().all(|character| {
        character.is_ascii_alphanumeric() || character == '-'
    });
    starts_with_alphanumeric
        && ends_with_alphanumeric
        && has_only_label_characters
}

proptest! {
    #[test]
    fn test_is_host_label_property_refuses_a_leading_hyphen(
        host in host_with_hyphens(),
        owner in path_part(),
        repository in path_part(),
    ) {
        let label = &host.labels[host.position];
        let tainted_label = format!("{}{label}", host.hyphens);
        let tainted_host = join_with_tainted_label(&host, tainted_label);

        let parsed = parse_at_host(&tainted_host, &owner, &repository);

        prop_assert_eq!(parsed, invalid_host(&tainted_host));
    }

    #[test]
    fn test_is_host_label_property_refuses_a_trailing_hyphen(
        host in host_with_hyphens(),
        owner in path_part(),
        repository in path_part(),
    ) {
        let label = &host.labels[host.position];
        let tainted_label = format!("{label}{}", host.hyphens);
        let tainted_host = join_with_tainted_label(&host, tainted_label);

        let parsed = parse_at_host(&tainted_host, &owner, &repository);

        prop_assert_eq!(parsed, invalid_host(&tainted_host));
    }

    #[test]
    fn test_is_host_label_property_refuses_edge_hyphens_in_every_form(
        label in host_label(),
        is_leading in any::<bool>(),
        owner in path_part(),
        repository in path_part(),
    ) {
        let tainted_label = if is_leading {
            format!("{HYPHEN}{label}")
        } else {
            format!("{label}{HYPHEN}")
        };
        let tainted_host = format!("{tainted_label}.example");
        let forms = [
            format!("{tainted_host}/{owner}/{repository}"),
            format!("https://{tainted_host}/{owner}/{repository}.git"),
            format!("HTTPS://{tainted_host}/{owner}/{repository}/"),
            format!("git@{tainted_host}:{owner}/{repository}.git"),
        ];

        for form in forms {
            let parsed = parse_repository_address(&form);
            prop_assert_eq!(parsed, invalid_host(&tainted_host));
        }
    }

    #[test]
    fn test_is_host_label_property_refuses_a_label_of_only_hyphens(
        hyphen_count in 1..=MAXIMUM_EDGE_HYPHENS,
        top_level in "[a-z]{2,6}",
    ) {
        let hyphens = HYPHEN.repeat(hyphen_count);
        let tainted_host = format!("{hyphens}.{top_level}");
        let address = format!("{tainted_host}/owner/app");

        let parsed = parse_repository_address(&address);

        prop_assert_eq!(parsed, invalid_host(&tainted_host));
    }

    #[test]
    fn test_is_host_label_property_matches_the_dns_label_rule(
        label in ANY_LABEL_TEXT,
        is_top_level in any::<bool>(),
    ) {
        let host = if is_top_level {
            format!("example.{label}")
        } else {
            format!("{label}.example")
        };
        let address = format!("{host}/owner/app");

        let is_accepted = parse_repository_address(&address).is_ok();

        prop_assert_eq!(is_accepted, follows_dns_label_rule(&label));
    }
}
