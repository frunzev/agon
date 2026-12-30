import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/library_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    show encodeScope;
import 'package:agent_orchestration/shared/data/models/library.dart'
    show SkillDraft;
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/node_wire_names.dart';
import '../support/random_catalog_json.dart';
import '../support/wire_json_edits.dart';

Map<String, Object?> _randomSkillDraftJson(Random random) {
  return <String, Object?>{
    'name': randomText(random),
    'summary': randomText(random),
    'instructions': randomText(random),
    'scope': randomScopeJson(random),
    'usage': pickOne(random, nodeSkillUsages),
    'improvement': pickOne(random, nodeSkillImprovements),
  };
}

void main() {
  test('test_read_skill_draft_fields_property_keeps_every_skill_field', () {
    final Random random = seededRandom(51102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = _randomSkillDraftJson(random);

      final SkillDraft skill = readSkillDraftFields(json);

      expect(skill.name, json['name']);
      expect(skill.summary, json['summary']);
      expect(skill.instructions, json['instructions']);
      expect(rereadThroughWire(encodeScope(skill.scope)), json['scope']);
      expect(skill.usage.wireName, json['usage']);
      expect(skill.improvement.wireName, json['improvement']);
    }
  });
}
