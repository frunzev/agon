import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/skill_content_values.dart'
    as node;
import 'package:agent_orchestration/bridge/codecs/workspace_values.dart'
    show encodeScope;
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/node_backed/mapping/skill_content_mapping.dart';

import '../../../support/random_inputs.dart';
import '../../../support/sample_scopes.dart';

SkillDraft _randomSkillDraft(Random random) {
  return SkillDraft(
    name: randomText(random),
    summary: randomText(random),
    instructions: randomText(random),
    scope: randomScope(random),
    usage: pickOne(random, SkillUsage.values),
    improvement: pickOne(random, SkillImprovement.values),
  );
}

void main() {
  test('test_map_skill_draft_to_node_property_keeps_every_field', () {
    final Random random = seededRandom(9322);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SkillDraft draft = _randomSkillDraft(random);

      final node.SkillContent content = mapSkillDraftToNode(draft);

      expect(content.skillName, draft.name);
      expect(content.summary, draft.summary);
      expect(content.instructions, draft.instructions);
      expect(encodeScope(content.scope), encodeScope(draft.scope));
      expect(content.usage, draft.usage);
      expect(content.improvement, draft.improvement);
    }
  });
}
