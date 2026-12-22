import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/item_draft_values.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';

import '../../support/random_inputs.dart';
import '../support/hostile_texts.dart';
import '../support/random_item_drafts.dart';
import '../support/wire_json_edits.dart';

const String _kindField = 'kind';

Set<DraftKind> _findFittingKinds(DraftedItem item) {
  return switch (item) {
    DraftedWork() => workDraftKinds.toSet(),
    DraftedSkill() => <DraftKind>{DraftKind.skill},
    DraftedRule() => <DraftKind>{DraftKind.rule},
  };
}

Matcher _isRefusedKind(DraftKind kind) {
  return throwsA(
    isA<ArgumentError>()
        .having((ArgumentError error) => error.invalidValue, 'value', kind)
        .having((ArgumentError error) => error.name, 'name', _kindField),
  );
}

void main() {
  test('test_encode_drafted_item_property_writes_the_given_kind', () {
    final Random random = seededRandom(50901);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DraftedItem item = randomHostileDraftedItem(random);
      final DraftKind kind = pickKindOfDraftedItem(random, item);

      final JsonObject encoded = encodeDraftedItem(item, kind);

      expect(encoded[_kindField], kind.wireName);
      expect(readField(encoded, _kindField, DraftKind.decode), same(kind));
    }
  });

  test('test_encode_drafted_item_property_refuses_a_contradicting_kind', () {
    final Random random = seededRandom(50902);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DraftedItem item = randomHostileDraftedItem(random);
      final Set<DraftKind> fittingKinds = _findFittingKinds(item);

      for (final DraftKind kind in DraftKind.values) {
        if (fittingKinds.contains(kind)) {
          expect(encodeDraftedItem(item, kind)[_kindField], kind.wireName);
        } else {
          expect(() => encodeDraftedItem(item, kind), _isRefusedKind(kind));
        }
      }
    }
  });

  test('test_encode_drafted_item_property_round_trips_through_the_wire', () {
    final Random random = seededRandom(50903);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DraftedItem item = randomHostileDraftedItem(random);
      final DraftKind kind = pickKindOfDraftedItem(random, item);
      final JsonObject encoded = encodeDraftedItem(item, kind);

      final DraftedItem decoded = decodeDraftedItem(
        rereadThroughWire(encoded),
      );

      expect(decoded.runtimeType, item.runtimeType);
      expect(encodeDraftedItem(decoded, kind), equals(encoded));
    }
  });

  test('test_encode_item_draft_change_property_sends_the_draft_and_note', () {
    final Random random = seededRandom(50904);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DraftedItem item = randomHostileDraftedItem(random);
      final DraftKind kind = pickKindOfDraftedItem(random, item);
      final String note = randomHostileText(random);
      final ItemDraftChange change = ItemDraftChange(draft: item, note: note);

      final JsonObject encoded = encodeItemDraftChange(change, kind);

      expect(encoded.keys, unorderedEquals(<String>['draft', 'note']));
      expect(encoded['note'], note);
      expect(encoded['draft'], equals(encodeDraftedItem(item, kind)));
    }
  });

  test(
    'test_encode_item_draft_change_property_refuses_a_contradicting_kind',
    () {
      final Random random = seededRandom(50905);

      for (int i = 0; i < propertyIterations; i += 1) {
        final DraftedItem item = randomHostileDraftedItem(random);
        final ItemDraftChange change = ItemDraftChange(
          draft: item,
          note: randomHostileText(random),
        );

        for (final DraftKind kind in DraftKind.values) {
          if (!_findFittingKinds(item).contains(kind)) {
            expect(
              () => encodeItemDraftChange(change, kind),
              _isRefusedKind(kind),
            );
          }
        }
      }
    },
  );
}
