import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/skill_change.dart';

Skill replaceSkillHistory(Skill skill, List<SkillChange> history) {
  return Skill(
    id: skill.id,
    name: skill.name,
    summary: skill.summary,
    instructions: skill.instructions,
    scope: skill.scope,
    usage: skill.usage,
    source: skill.source,
    improvement: skill.improvement,
    history: history,
  );
}
