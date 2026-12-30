import 'dart:io';

import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/pairing_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/bridge/commands/pairing_commands.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../shared/bridge/support/local_orchestration_server.dart';
import 'fake_agent_surroundings.dart';
import 'runner_node_process.dart';

typedef NodeExecution = Future<Reply> Function<Reply>(
  NodeCommand<Reply> command,
);

Future<RunnerNodeProcess> startClientNode({
  required Directory parentDirectory,
  required String deviceName,
}) async {
  final Directory nodeDirectory = Directory(
    '${parentDirectory.path}/$deviceName',
  )..createSync();
  final int appServerPort = await findFreePort();
  final RunnerNodeProcess clientNode = await RunnerNodeProcess.start(
    configuration: <String, Object?>{
      'data_directory': nodeDirectory.path,
      'machine_identity': <String, Object?>{'named': deviceName},
      'identity_store': 'hardware_or_file',
      'runner': 'off',
      'app_server_port': appServerPort,
    },
    surroundings: FakeAgentSurroundings.prepareIn(nodeDirectory),
  );
  addTearDown(clientNode.stop);
  return clientNode;
}

Future<void> pairClientDevice({
  required NodeExecution askHost,
  required NodeExecution askJoining,
  required String joiningName,
  required WorkspaceId workspaceId,
}) async {
  final node.StatusView status = await askHost(const node.StatusCommand());
  final node.PairingRequestScreen session = await askHost(
    const node.StartPairingCommand(),
  );
  await askJoining(
    node.JoinWithCodeCommand(
      serverAddress: status.hostedServerAddress,
      code: session.displayCode,
      deviceName: joiningName,
      role: node.DeviceRole.client,
    ),
  );
  await askHost(
    node.ApprovePairingCommand(
      code: session.code,
      workspaceIds: <WorkspaceId>[workspaceId],
    ),
  );

  final node.JoinStatusView asked = await askJoining(
    const node.JoinStatusCommand(),
  );
  await askJoining(
    node.ConfirmJoinWordsCommand(fingerprintWords: asked.fingerprintWords),
  );
  final node.JoinStatusView joined = await askJoining(
    const node.JoinStatusCommand(),
  );
  if (joined is! node.JoinApproved) {
    throw StateError('$joiningName was not approved: ${joined.joinState}');
  }
}
