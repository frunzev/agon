use std::collections::BTreeSet;

use agon_modules::devices::{
    DeviceRole, MOST_MISSED_TERMS, PeerAddress, ServerGroup, ServerGroupView,
    ServerStanding, ServerTerm, TrustRecord, choose_newer_group,
};
use agon_shared::encryption::DeviceIdentity;
use proptest::collection::vec;
use proptest::prelude::*;

use super::signed_revocation_properties::revocation_by;
use crate::support::granted_devices::{
    begin_record, describe_device, granted_after, let_in,
};
use crate::support::peer_samples::any_peer_address;
use crate::support::property_failure::fail;
use crate::support::signed_groups::{sign_group, sign_member};

const GROUP_CASES: u32 = 24;
const LAST_TERM: u64 = 6;
const MOST_ANSWERS: usize = 4;

#[derive(Debug)]
struct Host {
    device: DeviceIdentity,
    server: DeviceIdentity,
}

impl Host {
    fn generate() -> Result<Self, TestCaseError> {
        Ok(Self {
            device: DeviceIdentity::generate().map_err(fail)?,
            server: DeviceIdentity::generate().map_err(fail)?,
        })
    }

    fn lead_group(&self, answer: &Answer) -> ServerGroup {
        let address = answer.address.clone();
        let member = sign_member(&self.device, &self.server, address);
        sign_group(&self.device, member, answer.term_number)
    }
}

#[derive(Clone, Debug)]
struct Answer {
    address: PeerAddress,
    term_number: u64,
    is_active: bool,
}

fn any_answer() -> impl Strategy<Value = Answer> {
    (any_peer_address(), 1..=LAST_TERM, any::<bool>()).prop_map(
        |(address, term_number, is_active)| Answer {
            address,
            term_number,
            is_active,
        },
    )
}

fn begin_record_with(
    founder: &Host,
    trusted: &[Host],
) -> Result<TrustRecord, TestCaseError> {
    let mut record = begin_record(&founder.device)?;
    for host in trusted {
        let device = describe_device(&host.device, DeviceRole::Client);
        record.keep_proven(vec![let_in(
            device,
            &founder.device,
            granted_after(1),
        )]);
    }
    Ok(record)
}

fn view_of(group: ServerGroup, is_active: bool) -> ServerGroupView {
    let standing = if is_active {
        ServerStanding::Active
    } else {
        ServerStanding::Backup
    };
    ServerGroupView {
        group,
        standing,
        revision: 0,
        copies: Vec::new(),
        offline_devices: BTreeSet::new(),
        requested_backups: BTreeSet::new(),
        revocations: Vec::new(),
    }
}

fn number_of(term: Option<&ServerTerm>) -> u64 {
    term.map_or(0, |term| term.number)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GROUP_CASES))]

    #[test]
    fn test_choose_newer_group_property_the_highest_term_wins(
        saved in any_answer(),
        answers in vec(any_answer(), 0..MOST_ANSWERS),
    ) {
        let founder = Host::generate()?;
        let mut hosts = Vec::new();
        for _ in &answers {
            hosts.push(Host::generate()?);
        }
        let record = begin_record_with(&founder, &hosts)?;
        let saved_term = founder.lead_group(&saved).term;
        let views: Vec<ServerGroupView> = hosts
            .iter()
            .zip(&answers)
            .map(|(host, answer)| {
                view_of(host.lead_group(answer), answer.is_active)
            })
            .collect();
        let known_terms = views
            .iter()
            .filter_map(|view| view.group.term.clone())
            .chain(saved_term.clone());
        let highest = known_terms.reduce(|highest, term| {
            if term.outranks(&highest) { term } else { highest }
        });

        let chosen = choose_newer_group(&record, saved_term.as_ref(), views);

        let chosen_term = chosen.and_then(|group| group.term);
        prop_assert_eq!(chosen_term.or(saved_term), highest);
    }

    #[test]
    fn test_choose_newer_group_property_an_unproven_server_never_wins(
        saved in any_answer(),
        answer in any_answer(),
        is_removed in any::<bool>(),
        lead in 1..=LAST_TERM,
    ) {
        let founder = Host::generate()?;
        let other = Host::generate()?;
        let mut record = begin_record(&founder.device)?;
        if is_removed {
            record =
                begin_record_with(&founder, std::slice::from_ref(&other))?;
            record.remove(&other.device.device_id());
        }
        let saved_term = founder.lead_group(&saved).term;
        let higher = Answer {
            term_number: number_of(saved_term.as_ref()) + lead,
            ..answer
        };
        let view = view_of(other.lead_group(&higher), true);

        let chosen =
            choose_newer_group(&record, saved_term.as_ref(), vec![view]);

        prop_assert_eq!(chosen, None);
    }

    #[test]
    fn test_choose_newer_group_property_an_impossible_term_never_wins(
        saved in any_answer(),
        answer in any_answer(),
        terms_missed in prop_oneof![
            1..=MOST_MISSED_TERMS,
            MOST_MISSED_TERMS + 1..u64::MAX / 2,
        ],
    ) {
        let founder = Host::generate()?;
        let other = Host::generate()?;
        let record =
            begin_record_with(&founder, std::slice::from_ref(&other))?;
        let saved_term = founder.lead_group(&saved).term;
        let later = Answer {
            term_number: saved.term_number + terms_missed,
            ..answer
        };
        let view = view_of(other.lead_group(&later), later.is_active);

        let chosen =
            choose_newer_group(&record, saved_term.as_ref(), vec![view]);

        let is_possible = terms_missed <= MOST_MISSED_TERMS;
        prop_assert_eq!(chosen.is_some(), is_possible);
    }

    #[test]
    fn test_choose_newer_group_property_the_active_server_knows_its_members(
        active_first in any::<bool>(),
        answer in any_answer(),
        former_address in any_peer_address(),
    ) {
        let founder = Host::generate()?;
        let successor = Host::generate()?;
        let record =
            begin_record_with(&founder, std::slice::from_ref(&successor))?;
        let fresh = successor.lead_group(&answer);
        let mut outdated = fresh.clone();
        outdated.members.push(sign_member(
            &founder.device,
            &founder.server,
            former_address,
        ));
        let mut views =
            vec![view_of(outdated, false), view_of(fresh.clone(), true)];
        if active_first {
            views.reverse();
        }

        let chosen = choose_newer_group(&record, None, views);

        prop_assert_eq!(chosen, Some(fresh));
    }

    #[test]
    fn test_choose_newer_group_property_no_number_outweighs_a_revocation(
        followed in any_answer(),
        answer in any_answer(),
        claimed_lead in 0..=MOST_MISSED_TERMS * 3,
        shows_the_revocation in any::<bool>(),
    ) {
        let founder = Host::generate()?;
        let thief = Host::generate()?;
        let successor = Host::generate()?;
        let hosts = [thief, successor];
        let mut record = begin_record_with(&founder, &hosts)?;
        let [thief, successor] = hosts;
        let thief_id = thief.device.device_id();
        let claimed = Answer {
            term_number: answer.term_number + claimed_lead,
            ..followed
        };
        let saved_term = thief.lead_group(&claimed).term;
        let still_claimed = Answer {
            term_number: claimed.term_number + 1,
            ..claimed
        };
        let honest_group = successor.lead_group(&answer);
        let mut honest_view = view_of(honest_group.clone(), true);
        let revocation = revocation_by(&founder.device, &thief_id);
        if shows_the_revocation {
            honest_view.revocations.push(revocation.clone());
        }
        record.accept_revocations(&founder.device.device_id(), &[revocation]);

        let chosen = choose_newer_group(
            &record,
            saved_term.as_ref(),
            vec![view_of(thief.lead_group(&still_claimed), true), honest_view],
        );

        let is_followed = shows_the_revocation
            || honest_group.term.as_ref().is_some_and(|term| {
                saved_term.as_ref().is_some_and(|saved| term.outranks(saved))
            });
        prop_assert_eq!(chosen, is_followed.then_some(honest_group));
    }
}
