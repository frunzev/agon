import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/item_draft_values.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/codecs/library_values.dart';
import 'package:agent_orchestration/bridge/codecs/task_values.dart';
import 'package:agent_orchestration/bridge/codecs/workspace_values.dart'
    show encodeScope;
import 'package:agent_orchestration/data/models/library.dart' show SkillDraft;

import '../../support/random_inputs.dart';
import '../support/item_draft_command_shapes.dart';
import '../support/wire_json_edits.dart';

const String _kindField = 'kind';

void main() {
  test('test_read_draft_kind_property_reads_the_kind_field', () {
    final Random random = seededRandom(51101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomItemDraftJson(random);
      final JsonObject withoutKind = Map<String, Object?>.of(json);
      withoutKind.remove(_kindField);

      expect(readDraftKind(json).wireName, json[_kindField]);
      expect(() => readDraftKind(withoutKind), throwsFormatException);
    }
  });

  test('test_read_skill_draft_fields_property_keeps_every_skill_field', () {
    final Random random = seededRandom(51102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomSkillDraftJson(random);

      final SkillDraft skill = readSkillDraftFields(json);

      expect(skill.name, json['name']);
      expect(skill.summary, json['summary']);
      expect(skill.instructions, json['instructions']);
      expect(rereadThroughWire(encodeScope(skill.scope)), json['scope']);
      expect(skill.usage.wireName, json['usage']);
      expect(skill.improvement.wireName, json['improvement']);
    }
  });

  test('test_read_drafted_work_fields_property_keeps_every_work_field', () {
    final Random random = seededRandom(51103);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomWorkDraftJson(random);

      final DraftedWork work = readDraftedWorkFields(json);

      final JsonObject encoded = encodeDraftedItem(work, readDraftKind(json));
      expect(rereadThroughWire(encoded), equals(json));
    }
  });
}
