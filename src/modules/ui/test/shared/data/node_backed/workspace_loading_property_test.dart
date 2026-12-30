import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/node_backed/workspace_loading.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/node_json_primitives.dart';
import '../../bridge/support/random_account_json.dart';
import '../../bridge/support/random_catalog_json.dart';
import '../../bridge/support/scripted_node_transport.dart';

StatusView _randomStatus(Random random, Object? accountJson) {
  return StatusView.fromJson(<String, Object?>{
    ...randomStatusViewJson(random),
    'account': accountJson,
  });
}

void main() {
  test('test_load_workspaces_from_node_property_keeps_every_one', () async {
    final Random random = seededRandom(88211);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Object?> views = randomListOf(
        random,
        randomWorkspaceViewJson,
      );
      final ScriptedNodeTransport transport = ScriptedNodeTransport(
        answer: (String _) => encodeSuccessReply(views),
      );

      final List<Workspace> workspaces = await loadWorkspacesFromNode(
        channel: NodeCommandChannel(transport: transport),
        status: _randomStatus(random, randomAccountSummaryJson(random)),
      );

      expect(
        workspaces.map((Workspace workspace) => workspace.id.value).toList(),
        <Object?>[
          for (final Object? view in views)
            WorkspaceView.fromJson(view).workspace.id.value,
        ],
      );
      expect(workspaces.clear, throwsUnsupportedError);
      final RecordedExchange exchange = transport.exchanges.single;
      expect(
        jsonDecode(exchange.inputJson),
        containsPair(commandNameField, 'list_workspaces'),
      );
    }
  });

  test('test_load_workspaces_from_node_property_asks_only_members', () async {
    final Random random = seededRandom(88212);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ScriptedNodeTransport transport = ScriptedNodeTransport(
        answer: encodeErrorReply,
      );

      final List<Workspace> workspaces = await loadWorkspacesFromNode(
        channel: NodeCommandChannel(transport: transport),
        status: _randomStatus(random, null),
      );

      expect(workspaces, isEmpty);
      expect(transport.exchanges, isEmpty);
    }
  });
}
