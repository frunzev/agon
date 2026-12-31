import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/random_unconfirmed_json.dart';
import '../../bridge/support/scripted_node_transport.dart';

const int _iterations = 20;
const int _mostItems = 5;
const String _refusal = 'this request changed after it was shown';
const Set<node.ChangeArea> _reloadingAreas = <node.ChangeArea>{
  node.ChangeArea.devices,
  node.ChangeArea.workspaces,
  node.ChangeArea.projects,
  node.ChangeArea.skills,
  node.ChangeArea.rules,
  node.ChangeArea.tasks,
};

final class _ConfirmingNode {
  _ConfirmingNode(this.items);

  List<Map<String, Object?>> items;
  bool isRefusing = false;
  int listings = 0;
  final List<Map<String, Object?>> confirmed = <Map<String, Object?>>[];

  String answer(String inputJson) {
    final Map<String, Object?> command =
        jsonDecode(inputJson) as Map<String, Object?>;
    if (command['command'] == 'list_unconfirmed') {
      listings += 1;
      return encodeSuccessReply(items);
    }
    if (isRefusing) {
      return encodeErrorReply(_refusal);
    }
    confirmed.add(command);
    items = <Map<String, Object?>>[
      for (final Map<String, Object?> item in items)
        if (item['item_id'] != command['item_id']) item,
    ];
    return encodeSuccessReply(null);
  }

  NodeBackedUnconfirmedWorkRepository openRepository() {
    return NodeBackedUnconfirmedWorkRepository(
      channel: NodeCommandChannel(
        transport: ScriptedNodeTransport(answer: answer),
      ),
    );
  }
}

List<String> _listIds(NodeBackedUnconfirmedWorkRepository repository) {
  return <String>[
    for (final UnconfirmedItem item in repository.listUnconfirmed())
      item.itemId,
  ];
}

void main() {
  test('test_unconfirmed_work_repository_property_keeps_what_the_node_'
      'lists', () async {
    final Random random = seededRandom(7201500);
    for (int i = 0; i < _iterations; i += 1) {
      final _ConfirmingNode simulated = _ConfirmingNode(
        randomUnconfirmedJson(random, count: random.nextInt(_mostItems)),
      );
      final NodeBackedUnconfirmedWorkRepository repository = simulated
          .openRepository();

      await repository.load();

      final List<UnconfirmedItem> listed = repository.listUnconfirmed();
      expect(listed, hasLength(simulated.items.length));
      for (int j = 0; j < listed.length; j += 1) {
        final Map<String, Object?> sent = simulated.items[j];
        expect(listed[j].name, sent['name']);
        expect(listed[j].isFinished, sent['is_finished']);
        expect(listed[j].facts, hasLength((sent['facts']! as List).length));
      }
    }
  });

  test(
    'test_confirm_item_property_sends_what_was_shown_and_drops_it',
    () async {
      final Random random = seededRandom(7201600);
      for (int i = 0; i < _iterations; i += 1) {
        final _ConfirmingNode simulated = _ConfirmingNode(
          randomUnconfirmedJson(random, count: 1 + random.nextInt(_mostItems)),
        )..isRefusing = random.nextBool();
        final NodeBackedUnconfirmedWorkRepository repository = simulated
            .openRepository();
        await repository.load();
        final int chosen = random.nextInt(simulated.items.length);
        final Map<String, Object?> sent = simulated.items[chosen];
        final UnconfirmedItem shown = repository.listUnconfirmed()[chosen];

        final Future<void> confirming = repository.confirmItem(shown);

        if (simulated.isRefusing) {
          await expectLater(confirming, throwsA(anything));
          expect(_listIds(repository), contains(shown.itemId));
          continue;
        }
        await confirming;
        expect(simulated.confirmed.single['kind'], sent['kind']);
        expect(simulated.confirmed.single['item_id'], sent['item_id']);
        expect(simulated.confirmed.single['fingerprint'], sent['fingerprint']);
        expect(_listIds(repository), isNot(contains(shown.itemId)));
      }
    },
  );

  test(
    'test_apply_change_property_reloads_when_saved_work_may_differ',
    () async {
      for (final node.ChangeArea area in node.ChangeArea.values) {
        final _ConfirmingNode simulated = _ConfirmingNode(
          <Map<String, Object?>>[],
        );
        final NodeBackedUnconfirmedWorkRepository repository = simulated
            .openRepository();

        await repository.applyChange(node.AreaChanged(area: area));

        expect(simulated.listings, _reloadingAreas.contains(area) ? 1 : 0);
      }
    },
  );
}
