import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/codecs/library_values.dart';
import 'package:agent_orchestration/bridge/codecs/skill_content_values.dart';
import 'package:agent_orchestration/bridge/codecs/workspace_values.dart';

import '../../support/random_inputs.dart';
import '../support/random_catalog_json.dart';

void main() {
  test('test_to_json_property_writes_every_field_under_its_wire_name', () {
    final Random random = seededRandom(9321);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject scopeJson = randomScopeJson(random);
      final SkillUsage usage = pickOne(random, SkillUsage.values);
      final SkillImprovement improvement = pickOne(
        random,
        SkillImprovement.values,
      );
      final SkillContent content = SkillContent(
        skillName: randomText(random),
        summary: randomText(random),
        instructions: randomText(random),
        scope: decodeScope(scopeJson),
        usage: usage,
        improvement: improvement,
      );

      final JsonObject json = content.toJson();

      expect(json, <String, Object?>{
        'name': content.skillName,
        'summary': content.summary,
        'instructions': content.instructions,
        'scope': scopeJson,
        'usage': usage.wireName,
        'improvement': improvement.wireName,
      });
    }
  });
}
