import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/codecs/library_values.dart';
import 'package:agent_orchestration/bridge/codecs/skill_change_values.dart';
import 'package:agent_orchestration/bridge/codecs/workspace_values.dart'
    show encodeScope;

const String _personEditKind = 'person_edit';
const String _approvedAgentRunKind = 'approved_agent_run';
const String _automaticAgentRunKind = 'automatic_agent_run';

JsonObject encodeSkillChangeOrigin(SkillChangeOrigin origin) {
  return switch (origin) {
    PersonEdit() => <String, Object?>{'kind': _personEditKind},
    ApprovedAgentRun() => <String, Object?>{
      'kind': _approvedAgentRunKind,
      'run_id': origin.runId.value,
    },
    AutomaticAgentRun() => <String, Object?>{
      'kind': _automaticAgentRunKind,
      'run_id': origin.runId.value,
    },
  };
}

JsonObject encodeSkillChange(SkillChange change) {
  return <String, Object?>{
    'origin': encodeSkillChangeOrigin(change.origin),
    'saved_at': encodeMoment(change.savedAt),
    'replaced_instructions': change.replacedInstructions,
  };
}

JsonObject encodeSkill(Skill skill) {
  return <String, Object?>{
    'id': skill.id.value,
    'name': skill.name,
    'summary': skill.summary,
    'instructions': skill.instructions,
    'scope': encodeScope(skill.scope),
    'usage': skill.usage.wireName,
    'source': skill.source.wireName,
    'improvement': skill.improvement.wireName,
    'history': encodeEach(skill.history, encodeSkillChange),
  };
}

JsonObject encodeRule(Rule rule) {
  return <String, Object?>{
    'id': rule.id.value,
    'title': rule.title,
    'details': rule.details,
    'scope': encodeScope(rule.scope),
    'enabled': rule.enabled,
    'added_at': encodeMoment(rule.addedAt),
  };
}
