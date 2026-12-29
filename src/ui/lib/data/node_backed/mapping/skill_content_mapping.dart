import 'package:agent_orchestration/bridge/codecs/skill_content_values.dart'
    as node;
import 'package:agent_orchestration/data/models/library.dart';

node.SkillContent mapSkillDraftToNode(SkillDraft draft) {
  return node.SkillContent(
    skillName: draft.name,
    summary: draft.summary,
    instructions: draft.instructions,
    scope: draft.scope,
    usage: draft.usage,
    improvement: draft.improvement,
  );
}
