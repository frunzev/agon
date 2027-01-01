use crate::agents::render_agents_markdown;
use crate::tasks::shared::RunAssignment;

const RULES_GUIDANCE: &str = "The person set these rules for every agent. \
    Follow them in everything you do here. They replace all rules you were \
    told before.";
const NO_RULES_NOW: &str = "# Rules\n\nNo rules are set here now. Rules you \
    were told before no longer apply.";

pub(crate) fn tell_rules(assignment: &RunAssignment) -> Option<String> {
    let project = assignment.project.as_ref()?;
    let rules = render_agents_markdown(
        &assignment.rules,
        project.workspace_id,
        project.id,
    );
    if rules.is_empty() {
        return None;
    }
    Some(format!("{rules}\n{RULES_GUIDANCE}"))
}

pub(crate) fn tell_rules_again(assignment: &RunAssignment) -> Option<String> {
    let may_have_been_told = !assignment.rules.is_empty();
    tell_rules(assignment)
        .or_else(|| may_have_been_told.then(|| NO_RULES_NOW.to_owned()))
}
