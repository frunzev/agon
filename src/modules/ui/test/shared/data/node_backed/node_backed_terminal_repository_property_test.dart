import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_terminals.dart';
import '../../bridge/support/scripted_node_transport.dart';
import '../../bridge/support/terminal_command_shapes.dart';

const String _openedId = 'opened-by-the-node';

typedef _Sent = ({String command, Object? terminalId});

final class _TerminalNode {
  _TerminalNode({required this.reply});

  final Object? reply;
  late final ScriptedNodeTransport transport = ScriptedNodeTransport(
    answer: (String _) => encodeSuccessReply(reply),
  );
  late final NodeBackedTerminalRepository repository =
      NodeBackedTerminalRepository(
        channel: NodeCommandChannel(transport: transport),
      );

  JsonObject get onlyRequest {
    return decodeObject(jsonDecode(transport.exchanges.single.inputJson));
  }

  _Sent get onlyTerminalRequest {
    return (
      command: onlyRequest['command']! as String,
      terminalId: onlyRequest['terminal_id'],
    );
  }
}

void main() {
  test('test_open_property_a_task_opens_in_its_own_folder', () async {
    final Random random = seededRandom(67001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final TerminalPlace place = randomTerminalPlace(random);
      final TerminalSize size = randomTerminalSize(random);
      final _TerminalNode node = _TerminalNode(
        reply: const <String, Object?>{'terminal_id': _openedId},
      );
      final TerminalId opened = await node.repository.open(
        place: place,
        size: size,
      );
      final RunId? runId = place.runId;

      expect(opened, const TerminalId(_openedId));
      expect(node.onlyRequest, <String, Object?>{
        'command': runId == null ? 'open_terminal' : 'open_task_terminal',
        'runner_id': place.runnerId.value,
        if (runId != null) 'run_id': runId.value,
        'columns': size.columns,
        'rows': size.rows,
      });
    }
  });

  test('test_read_newer_than_property_returns_the_nodes_screen', () async {
    final Random random = seededRandom(67002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject reply = randomTerminalJson(random);
      final _TerminalNode node = _TerminalNode(reply: reply);
      final RunnerTerminal terminal = await node.repository.readNewerThan(
        terminalId: const TerminalId(_openedId),
        seenVersion: i,
      );

      expect(encodeTerminalReply(terminal), reply);
      expect(node.onlyRequest['seen_version'], i);
    }
  });

  test('test_type_property_keys_reach_the_node_unchanged', () async {
    final Random random = seededRandom(67003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String keys = randomText(random);
      final _TerminalNode node = _TerminalNode(reply: null);
      await node.repository.type(
        terminalId: const TerminalId(_openedId),
        keys: keys,
      );

      expect(node.onlyRequest['keys'], keys);
      expect(node.onlyTerminalRequest, (
        command: 'type_terminal',
        terminalId: _openedId,
      ));
    }
  });

  test('test_resize_property_and_close_name_their_terminal', () async {
    final Random random = seededRandom(67004);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _TerminalNode resized = _TerminalNode(reply: null);
      final _TerminalNode closed = _TerminalNode(reply: null);
      final TerminalId terminalId = TerminalId(randomText(random));
      await resized.repository.resize(
        terminalId: terminalId,
        size: randomTerminalSize(random),
      );
      await closed.repository.close(terminalId);

      expect(resized.onlyTerminalRequest, (
        command: 'resize_terminal',
        terminalId: terminalId.value,
      ));
      expect(closed.onlyTerminalRequest, (
        command: 'close_terminal',
        terminalId: terminalId.value,
      ));
    }
  });
}
