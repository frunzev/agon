import 'package:agent_orchestration/shared/bridge/codecs/skill_content_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/library.dart';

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
