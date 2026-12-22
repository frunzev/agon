import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/item_draft_values.dart'
    as node;
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/node_backed/mapping.dart';

import '../../bridge/support/item_draft_command_shapes.dart';
import '../../bridge/support/node_json_primitives.dart';
import '../../support/random_inputs.dart';

void main() {
  test('test_map_item_draft_from_node_property_keeps_every_problem', () {
    final Random random = seededRandom(8102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> problems = <String>[
        for (final Object? problem in randomTexts(random)) problem! as String,
      ];
      final JsonObject draftJson = randomItemDraftJson(random);
      final node.ItemDraftDone done = node.ItemDraftDone(
        kind: node.readDraftKind(draftJson),
        draft: node.decodeDraftedItem(draftJson),
        problems: problems,
      );

      final ItemDraft draft = mapItemDraftFromNode(done);

      expect(draft.problems, equals(problems));
    }
  });
}
