use orchestration_api::updates::ChangeTopic;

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

    pub fn unchanged(outcome: Outcome) -> Self {
        Self {
            outcome,
            effect: ChangeEffect::Discarded,
        }
    }

    pub fn saved_without_record(outcome: Outcome) -> Self {
        Self {
            outcome,
            effect: ChangeEffect::SavedWithoutRecord,
        }
    }
}
