use std::collections::VecDeque;
use std::net::SocketAddr;

use crate::doorkeeper::Route;
use crate::doorkeeper::door_message::{Challenge, Introduction};
use crate::doorkeeper::packet_times::Freshness;
use crate::sealed_datagram::{SECOND, SendTime};

const ANSWER_LIMIT: SendTime = 5 * SECOND;
const QUESTION_PAUSE: SendTime = SECOND / 4;
const REMEMBERED_QUESTION_LIMIT: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reason {
    OwnChoice,
    ExpectedPlace,
    NewPlace,
    CopiedFrom,
}

impl Reason {
    pub(super) fn for_unexpected(freshness: Freshness) -> Self {
        if freshness == Freshness::Newest {
            Self::NewPlace
        } else {
            Self::CopiedFrom
        }
    }

    fn most_asked_at_once(self) -> usize {
        match self {
            Self::OwnChoice => REMEMBERED_QUESTION_LIMIT,
            Self::ExpectedPlace => 8,
            Self::NewPlace => 4,
            Self::CopiedFrom => 2,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Question {
    pub(super) route: Route,
    pub(super) challenge: Challenge,
    pub(super) reason: Reason,
    pub(super) asked_at: SendTime,
    pub(super) is_open: bool,
    pub(super) unanswered_challenge: Option<Challenge>,
}

impl Question {
    fn leads_along(&self, route: Route) -> bool {
        let own_place = self.route.local;
        self.route.remote == route.remote
            && (own_place.is_none() || own_place == route.local)
    }
}

#[derive(Debug, Default)]
pub(super) struct Questions {
    newest_last: VecDeque<Question>,
}

impl Questions {
    pub(super) fn may_ask(
        &self,
        route: Route,
        reason: Reason,
        now: SendTime,
    ) -> bool {
        let mut asked_count = 0;
        for question in &self.newest_last {
            if now.abs_diff(question.asked_at) > QUESTION_PAUSE {
                continue;
            }
            if question.is_open && question.leads_along(route) {
                return false;
            }
            if question.reason == reason {
                asked_count += 1;
            }
        }
        asked_count < reason.most_asked_at_once()
    }

    pub(super) fn is_choice(&self, place: SocketAddr, now: SendTime) -> bool {
        self.newest_last.iter().any(|question| {
            question.route.remote == place
                && question.reason == Reason::OwnChoice
                && now.abs_diff(question.asked_at) <= ANSWER_LIMIT
        })
    }

    pub(super) fn note(&mut self, question: Question) {
        if self.newest_last.len() == REMEMBERED_QUESTION_LIMIT {
            self.newest_last.pop_front();
        }
        self.newest_last.push_back(question);
    }

    pub(super) fn settle(
        &mut self,
        route: Route,
        introduction: &Introduction,
        now: SendTime,
    ) -> Option<Question> {
        let challenge = introduction.challenge;
        let answered_question =
            self.newest_last.iter().copied().find(|question| {
                question.is_open
                    && question.leads_along(route)
                    && question.challenge == challenge
                    && now.abs_diff(question.asked_at) <= ANSWER_LIMIT
            })?;

        for question in &mut self.newest_last {
            let is_other_choice = question.reason == Reason::OwnChoice
                && answered_question.reason == Reason::OwnChoice
                && introduction.names(route.remote);
            if question.challenge == challenge || is_other_choice {
                question.is_open = false;
            }
        }
        Some(answered_question)
    }
}
