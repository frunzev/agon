import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/old_copy.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/native/node_entry_point.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/scripted_node_transport.dart';
import '../../../shared/data/node_backed/support/simulated_server_group.dart';
import '../../../support/random_inputs.dart';
import 'support/random_old_copies.dart';

const int _iterations = 20;
const int _mostLooks = 5;

ScriptedNodeTransport _simulateNode({
  required bool isReachable,
  required DateTime seenAt,
  required DateTime? savedAt,
}) {
  final String health = encodeSuccessReply(<String, Object?>{
    'reachable': isReachable,
    'checked_at': seenAt.toIso8601String(),
    'problem': null,
    'old_copy_saved_at': savedAt?.toIso8601String(),
    'answering_devices': const <Object?>[],
  });
  return ScriptedNodeTransport(answer: (String _) => health);
}

void _expectOnlyCommands(ScriptedNodeTransport node, String commandName) {
  for (final RecordedExchange exchange in node.exchanges) {
    final JsonObject command = decodeObject(jsonDecode(exchange.inputJson));
    expect(exchange.entryPoint, NodeEntryPoint.handleCommand);
    expect(readField(command, 'command', decodeText), commandName);
  }
}

void main() {
  test('test_find_old_copy_on_node_property_tells_what_the_node_'
      'sees', () async {
    final Random random = seededRandom(95241);

    for (int i = 0; i < _iterations; i += 1) {
      final OldCopy copy = randomOldCopy(random);
      final bool isReachable = random.nextBool();
      final ScriptedNodeTransport askingNode = _simulateNode(
        isReachable: isReachable,
        seenAt: copy.seenAt,
        savedAt: copy.savedAt,
      );
      final ScriptedNodeTransport quietNode = _simulateNode(
        isReachable: isReachable,
        seenAt: copy.seenAt,
        savedAt: null,
      );
      final int lookCount = 1 + random.nextInt(_mostLooks);

      for (int look = 0; look < lookCount; look += 1) {
        final OldCopyFinding found = await findOldCopyOnNode(
          NodeCommandChannel(transport: askingNode),
        );
        final OldCopyFinding missing = await findOldCopyOnNode(
          NodeCommandChannel(transport: quietNode),
        );

        expect(found.oldCopy?.savedAt, copy.savedAt);
        expect(found.oldCopy?.seenAt, copy.seenAt);
        expect(missing.oldCopy, isNull);
        expect(found.isServerBack, isReachable);
        expect(missing.isServerBack, isReachable);
      }

      expect(askingNode.exchanges, hasLength(lookCount));
      _expectOnlyCommands(askingNode, 'retry_server');
      _expectOnlyCommands(quietNode, 'retry_server');
    }
  });

  test('test_take_over_on_node_property_the_same_node_goes_on', () async {
    final Random random = seededRandom(95242);

    for (int i = 0; i < _iterations; i += 1) {
      final String refusal = randomText(random);
      final ScriptedNodeTransport willingNode = ScriptedNodeTransport(
        answer: (String _) => encodeSuccessReply(describeStandaloneServer()),
      );
      final ScriptedNodeTransport refusingNode = ScriptedNodeTransport(
        answer: (String _) => encodeErrorReply(refusal),
      );

      final NodeCommandChannel usedNode = await takeOverOnNode(
        NodeCommandChannel(transport: willingNode),
      );
      final Future<NodeCommandChannel> refused = takeOverOnNode(
        NodeCommandChannel(transport: refusingNode),
      );

      expect(usedNode.transport, same(willingNode));
      await expectLater(refused, throwsA(isNotNull));
      expect(willingNode.exchanges, hasLength(1));
      _expectOnlyCommands(willingNode, 'take_over_app_server');
      _expectOnlyCommands(refusingNode, 'take_over_app_server');
    }
  });
}
