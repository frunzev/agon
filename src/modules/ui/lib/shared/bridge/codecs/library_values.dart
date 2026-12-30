import 'package:agent_orchestration/shared/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/skill_change_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';

export 'package:agent_orchestration/shared/data/models/library.dart'
    show Rule, Skill, SkillImprovement, SkillSource, SkillUsage;

SkillDraft readSkillDraftFields(JsonObject fields) {
  return SkillDraft(
    name: readField(fields, 'name', decodeText),
    summary: readField(fields, 'summary', decodeText),
    instructions: readField(fields, 'instructions', decodeText),
    scope: readField(fields, 'scope', decodeScope),
    usage: readField(fields, 'usage', SkillUsage.decode),
    improvement: readField(fields, 'improvement', SkillImprovement.decode),
  );
}

RuleDraft readRuleDraftFields(JsonObject fields) {
  return RuleDraft(
    title: readField(fields, 'title', decodeText),
    details: readField(fields, 'details', decodeText),
    scope: readField(fields, 'scope', decodeScope),
  );
}

Skill decodeSkill(Object? json) {
  final JsonObject fields = decodeObject(json);
  final SkillDraft draft = readSkillDraftFields(fields);

  return Skill(
    id: readField(fields, 'id', decodeSkillId),
    name: draft.name,
    summary: draft.summary,
    instructions: draft.instructions,
    scope: draft.scope,
    usage: draft.usage,
    source: readField(fields, 'source', SkillSource.decode),
    improvement: draft.improvement,
    history: readListFieldWhenPresent(fields, 'history', decodeSkillChange),
  );
}

Rule decodeRule(Object? json) {
  final JsonObject fields = decodeObject(json);
  return Rule(
    id: readField(fields, 'id', decodeRuleId),
    title: readField(fields, 'title', decodeText),
    details: readField(fields, 'details', decodeText),
    scope: readField(fields, 'scope', decodeScope),
    enabled: readField(fields, 'enabled', decodeFlag),
    addedAt: readField(fields, 'added_at', decodeMoment),
  );
}
