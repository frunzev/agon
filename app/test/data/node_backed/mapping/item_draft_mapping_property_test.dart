import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/item_draft_values.dart'
    as node;
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/node_backed/mapping.dart';

import '../../../bridge/support/hostile_texts.dart';
import '../../../bridge/support/random_item_drafts.dart';
import '../../../support/random_inputs.dart';

node.ItemDraftDone _randomDone(Random random, List<String> problems) {
  final DraftedItem item = randomHostileDraftedItem(random);
  return node.ItemDraftDone(
    kind: pickKindOfDraftedItem(random, item),
    draft: item,
    problems: problems,
  );
}

void main() {
  test('test_map_item_draft_from_node_property_freezes_hostile_problems', () {
    final Random random = seededRandom(72501);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> problems = randomHostileTexts(random);
      final node.ItemDraftDone done = _randomDone(random, problems);

      final ItemDraft draft = mapItemDraftFromNode(done);

      expect(draft.problems, problems);
      expect(() => draft.problems.add(''), throwsUnsupportedError);
    }
  });

  test('test_map_item_draft_from_node_property_keeps_the_drafted_item', () {
    final Random random = seededRandom(72502);

    for (int i = 0; i < propertyIterations; i += 1) {
      final node.ItemDraftDone done = _randomDone(
        random,
        randomHostileTexts(random),
      );

      final ItemDraft draft = mapItemDraftFromNode(done);

      expect(identical(draft.item, done.draft), isTrue);
    }
  });
}
