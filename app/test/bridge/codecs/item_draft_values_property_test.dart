import 'dart:convert';
import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/item_draft_values.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';

import '../../support/random_inputs.dart';
import '../support/arbitrary_json.dart';
import '../support/decoding_outcome.dart';
import '../support/item_draft_command_shapes.dart';
import '../support/wire_name_checks.dart';

const WireNameFamily _draftKindFamily = WireNameFamily(
  typeName: 'draft_kind',
  choices: DraftKind.values,
  nodeNames: nodeDraftKinds,
  decode: DraftKind.decode,
);

const String _kindField = 'kind';

const List<String> _kindsTheAppDoesNotDraft = <String>[
  'project',
  'Task',
  'jobs',
  'work',
  '',
];

const Set<String> _optionalWorkDraftFields = <String>{
  'project_id',
  'approval_policy',
  'schedule',
};

Object? _randomKindTheAppDoesNotDraft(Random random) {
  final Object? arbitraryKind = randomArbitraryJson(random);
  if (nodeDraftKinds.contains(arbitraryKind)) {
    return pickOne(random, _kindsTheAppDoesNotDraft);
  }
  if (random.nextBool()) {
    return pickOne(random, _kindsTheAppDoesNotDraft);
  }
  return arbitraryKind;
}

void main() {
  testWireNameDecodeProperties(_draftKindFamily, 50701);

  test('test_decode_drafted_item_property_kind_picks_the_family', () {
    final Random random = seededRandom(50703);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomItemDraftJson(random);

      final DraftedItem draft = decodeDraftedItem(json);

      switch (json[_kindField]) {
        case 'task' || 'job':
          expect(draft, isA<DraftedWork>());
        case 'skill':
          expect(draft, isA<DraftedSkill>());
        case 'rule':
          expect(draft, isA<DraftedRule>());
        default:
          fail('the generator made an unknown kind ${json[_kindField]}');
      }
    }
  });

  test('test_decode_drafted_item_property_round_trips_node_json', () {
    final Random random = seededRandom(50704);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomItemDraftJson(random);
      final DraftedItem draft = decodeDraftedItem(json);

      final JsonObject encoded = encodeDraftedItem(draft, readDraftKind(json));
      final String jsonText = jsonEncode(encoded);

      expect(jsonDecode(jsonText), equals(json));
    }
  });

  test('test_decode_drafted_item_property_rejects_unknown_kinds', () {
    final Random random = seededRandom(50705);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomItemDraftJson(random);
      final JsonObject withoutKind = Map<String, Object?>.of(json);
      withoutKind.remove(_kindField);
      json[_kindField] = _randomKindTheAppDoesNotDraft(random);

      expect(() => decodeDraftedItem(json), throwsFormatException);
      expect(() => decodeDraftedItem(withoutKind), throwsFormatException);
    }
  });

  test('test_decode_drafted_item_property_only_options_may_go', () {
    final Random random = seededRandom(50706);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomItemDraftJson(random);
      final DraftKind kind = readDraftKind(json);
      final String missingField = pickOne(random, json.keys.toList());
      json.remove(missingField);

      if (_optionalWorkDraftFields.contains(missingField)) {
        final DraftedItem draft = decodeDraftedItem(json);
        expect(encodeDraftedItem(draft, kind)[missingField], isNull);
      } else {
        expect(() => decodeDraftedItem(json), throwsFormatException);
      }
    }
  });

  test('test_decode_drafted_item_property_malformed_json_raises_format', () {
    final Random random = seededRandom(50709);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Object? mutatedJson = mutateJson(
        random,
        randomItemDraftJson(random),
      );

      expect(
        attemptDecoding(() => decodeDraftedItem(mutatedJson)),
        isIn(DecodingOutcome.values),
      );
    }
  });
}
