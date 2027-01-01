use agon_modules::agents::{AgentChoice, AgentKind};
use agon_modules::devices::{Device, DeviceRole};
use agon_modules::tasks::{
    ChatAuthor, ChatMessage, SentMessage, leave_out_unconfirmed,
};
use agon_shared::encryption::{DeviceIdentity, SignedItem, prove_item};
use agon_shared::ids::{RunId, WorkspaceId};
use chrono::TimeDelta;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::support::entity_strategies::{
    sample_chat_message, sample_run, sample_time,
};
use crate::support::granted_devices::describe_device;
use crate::support::property_failure::fail;

const MOST_MESSAGES: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Origin {
    Honest,
    Agent,
    Unsigned,
    ChangedText,
    ChangedChoice,
    ChangedStep,
    ChangedTime,
    RunnerSigned,
    OtherRun,
    Repeated,
}

fn any_origin() -> impl Strategy<Value = Origin> {
    prop_oneof![
        3 => Just(Origin::Honest),
        1 => Just(Origin::Agent),
        1 => Just(Origin::Unsigned),
        1 => Just(Origin::ChangedText),
        1 => Just(Origin::ChangedChoice),
        1 => Just(Origin::ChangedStep),
        1 => Just(Origin::ChangedTime),
        1 => Just(Origin::RunnerSigned),
        1 => Just(Origin::OtherRun),
        2 => Just(Origin::Repeated),
    ]
}

struct Senders {
    client: DeviceIdentity,
    runner: DeviceIdentity,
    run_id: RunId,
}

impl Senders {
    fn list(&self, workspace_id: WorkspaceId) -> Vec<Device> {
        let roles = [
            (&self.client, DeviceRole::Client),
            (&self.runner, DeviceRole::Runner),
        ];
        roles
            .map(|(identity, role)| Device {
                workspaces: vec![workspace_id],
                ..describe_device(identity, role)
            })
            .to_vec()
    }

    fn send(
        &self,
        origin: Origin,
        plain: ChatMessage,
        earlier: &[ChatMessage],
    ) -> Result<ChatMessage, TestCaseError> {
        if origin == Origin::Repeated
            && let Some(repeated) = earlier.last()
        {
            return Ok(repeated.clone());
        }
        let signer = match origin {
            Origin::RunnerSigned => &self.runner,
            _ => &self.client,
        };
        let run_id = match origin {
            Origin::OtherRun => RunId(Uuid::from_u128(404)),
            _ => self.run_id,
        };
        let sent = SentMessage {
            run_id,
            message: &plain,
        };
        let proof = prove_item(signer, &sent, plain.at).map_err(fail)?;
        let message = ChatMessage {
            proof: Some(proof),
            ..plain
        };
        Ok(match origin {
            Origin::Agent => ChatMessage {
                author: ChatAuthor::Agent,
                proof: None,
                ..message
            },
            Origin::Unsigned => ChatMessage {
                proof: None,
                ..message
            },
            Origin::ChangedText => ChatMessage {
                text: format!("{}!", message.text),
                ..message
            },
            Origin::ChangedChoice => ChatMessage {
                choice: Some(AgentChoice::plain(AgentKind::Codex)),
                ..message
            },
            Origin::ChangedStep => ChatMessage {
                for_step: Some("another".to_owned()),
                ..message
            },
            Origin::ChangedTime => ChatMessage {
                at: message.at + TimeDelta::seconds(1),
                ..message
            },
            _ => message,
        })
    }
}

proptest! {
    #[test]
    fn test_sent_message_property_words_to_everyone_keep_their_signed_form(
        text in "\\PC{0,40}",
        named_step in proptest::option::of("[a-z]{1,12}"),
    ) {
        let message = ChatMessage {
            for_step: named_step.clone(),
            ..sample_chat_message(&text)
        };
        let sent = SentMessage {
            run_id: RunId(Uuid::from_u128(1)),
            message: &message,
        };

        let signed = serde_json::to_value(sent.statement()).map_err(fail)?;

        let mut expected = json!({ "text": text, "choice": null });
        if let Some(named_step) = named_step {
            expected["for_step"] = json!(named_step);
        }
        prop_assert_eq!(signed, expected);
    }

    #[test]
    fn test_leave_out_unconfirmed_property_only_what_the_person_sent_is_read(
        drawn in vec(("[a-z ]{1,16}", any_origin()), 1..=MOST_MESSAGES),
    ) {
        let mut run = sample_run(&[]);
        let senders = Senders {
            client: DeviceIdentity::generate().map_err(fail)?,
            runner: DeviceIdentity::generate().map_err(fail)?,
            run_id: run.id,
        };
        let workspace_id = WorkspaceId(Uuid::from_u128(7));
        run.chat = Vec::new();
        let mut is_kept = Vec::new();
        for (second, (text, origin)) in drawn.iter().enumerate() {
            let second = i64::try_from(second).map_err(fail)?;
            let plain = ChatMessage {
                at: sample_time() + TimeDelta::minutes(second),
                ..sample_chat_message(text)
            };
            let sent = senders.send(*origin, plain, &run.chat)?;
            let is_repeated = run.chat.contains(&sent);
            is_kept.push(match origin {
                Origin::Honest | Origin::Agent => true,
                Origin::Repeated => {
                    !is_repeated || sent.author == ChatAuthor::Agent
                }
                _ => false,
            });
            run.chat.push(sent);
        }

        let mut opened = run.chat.clone();
        let devices = senders.list(workspace_id);
        leave_out_unconfirmed(&mut opened, &run, &devices, workspace_id);

        prop_assert_eq!(opened.len(), run.chat.len());
        for ((read, sent), kept) in
            opened.iter().zip(&run.chat).zip(is_kept)
        {
            prop_assert_eq!(read.author, sent.author);
            prop_assert_eq!(read.text == sent.text, kept, "{:?}", sent);
            prop_assert!(kept || read.choice.is_none());
        }
    }
}
