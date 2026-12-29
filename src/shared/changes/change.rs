use super::change_topic::ChangeTopic;

#[derive(Debug)]
pub struct Change<Outcome> {
    pub outcome: Outcome,
    pub effect: ChangeEffect,
}

#[derive(Debug)]
pub enum ChangeEffect {
    Discarded,
    SavedWithoutRecord,
    Recorded(ChangeRecord),
}

#[derive(Debug)]
pub struct ChangeRecord {
    pub topic: ChangeTopic,
    pub event_text: String,
    pub detail: Option<String>,
}

impl<Outcome> Change<Outcome> {
    #[must_use]
    pub fn recorded(
        outcome: Outcome,
        topic: ChangeTopic,
        event_text: String,
    ) -> Self {
        Self {
            outcome,
            effect: ChangeEffect::Recorded(ChangeRecord {
                topic,
                event_text,
                detail: None,
            }),
        }
    }

    #[must_use]
    pub fn recorded_with_detail(
        outcome: Outcome,
        topic: ChangeTopic,
        event_text: String,
        detail: String,
    ) -> Self {
        Self {
            outcome,
            effect: ChangeEffect::Recorded(ChangeRecord {
                topic,
                event_text,
                detail: Some(detail),
            }),
        }
    }

    #[must_use]
    pub fn unchanged(outcome: Outcome) -> Self {
        Self {
            outcome,
            effect: ChangeEffect::Discarded,
        }
    }

    #[must_use]
    pub fn saved_without_record(outcome: Outcome) -> Self {
        Self {
            outcome,
            effect: ChangeEffect::SavedWithoutRecord,
        }
    }
}
