import 'dart:math';

import 'package:agent_orchestration/bridge/codecs/account_values.dart';
import 'package:agent_orchestration/bridge/codecs/catalog_views.dart';
import 'package:agent_orchestration/bridge/codecs/change_values.dart';
import 'package:agent_orchestration/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/bridge/commands/account_commands.dart';
import 'package:agent_orchestration/bridge/commands/device_commands.dart';
import 'package:agent_orchestration/bridge/commands/node_command.dart';
import 'package:agent_orchestration/bridge/node/node_change_feed.dart';
import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/bridge/node/node_command_failure.dart';
import 'package:agent_orchestration/bridge/node/node_lifecycle.dart';
import 'package:agent_orchestration/bridge/node/runner_settings.dart';
import 'package:flutter_test/flutter_test.dart';

import '../data/node_backed/support/host_account_harness.dart'
    show findHostLibrarySkipReason;
import '../support/random_inputs.dart';
import 'native/support/bundled_node_library.dart';
import 'support/all_command_shapes.dart';
import 'support/command_shape.dart';
import 'support/host_node_rig.dart';
import 'support/local_orchestration_server.dart';
import 'support/no_runner.dart';
import 'support/node_catalog_flow.dart';
import 'support/test_side_node_commands.dart';

const int _contractIterations = 4;
const List<String> _parsingFailurePrefixes = <String>[
  'invalid arguments for',
  'unknown command',
  'a command must be',
  'invalid configuration',
];
const Timeout _integrationTimeout = Timeout(Duration(minutes: 3));

void _ignoreRecovery() {}

void _ignorePoll() {}

Future<void> _expectNodeNotStarted(NodeCommandChannel channel) async {
  await expectLater(
    channel.execute(const StatusCommand()),
    throwsA(
      isA<NodeCommandFailure>().having(
        (NodeCommandFailure failure) => failure.message,
        'message',
        startsWith(notStartedMessagePrefix),
      ),
    ),
  );
}

void main() {
  final String? skipReason = findHostLibrarySkipReason();
  final HostNodeRig node = HostNodeRig(folderPrefix: 'node_bridge_');

  final NodeCommandChannel channel = node.channel;

  setUp(node.createWorkingDirectory);

  tearDown(node.deleteWorkingDirectory);

  test('test_execute_property_refuses_commands_before_start', () async {
    await _expectNodeNotStarted(channel);
  }, skip: skipReason);

  test(
    'test_encode_node_command_property_node_parses_every_command',
    () async {
      final Random random = seededRandom(5301);
      await node.startWithRunner(const NoRunner());

      for (final CommandShape shape in allCommandShapes) {
        for (int i = 0; i < _contractIterations; i += 1) {
          final NodeCommand<Object?> command = shape.buildCommand(random);
          final String? problem = await _readNodeProblem(channel, command);
          if (problem == null) {
            continue;
          }

          for (final String prefix in _parsingFailurePrefixes) {
            expect(
              problem,
              isNot(startsWith(prefix)),
              reason: shape.commandName,
            );
          }
        }
      }
    },
    skip: skipReason,
    timeout: _integrationTimeout,
  );

  test(
    'test_create_account_property_new_workspace_is_listed',
    () async {
      final LocalOrchestrationServer server = await node.startServer();
      await node.startWithRunner(const NoRunner());

      final StatusView statusBefore = await channel.execute(
        const StatusCommand(),
      );
      final AccountSummary account = await channel.execute(
        CreateAccountCommand(
          serverAddress: server.address,
          setupCode: server.readSetupCode(),
          deviceName: 'laptop',
          role: DeviceRole.client,
          workspaceName: 'home',
        ),
      );
      final List<WorkspaceView> workspaces = await channel.execute(
        const ListWorkspacesCommand(),
      );
      final StatusView statusAfter = await channel.execute(
        const StatusCommand(),
      );

      expect(statusBefore.account, isNull);
      expect(account.device.name, 'laptop');
      expect(account.workspaces.single.name, 'home');
      expect(workspaces.single.workspace.id, account.workspaces.single.id);
      expect(workspaces.single.workspace.name, 'home');
      expect(workspaces.single.projectCount, 0);
      expect(statusAfter.account?.device.id, account.device.id);
      expect(statusAfter.serverReachable, isTrue);

      await expectNodeCatalogFlow(
        channel: channel,
        workspaceId: account.workspaces.single.id,
        deviceId: account.device.id,
      );

      final ChangeNotification firstChange = await NodeChangeFeed(
        channel: channel,
        retryDelay: Duration.zero,
        onRecovered: _ignoreRecovery,
        onPolled: _ignorePoll,
      ).watchChanges(afterSequence: 0).first;
      expect(firstChange.sequence, greaterThan(0));
    },
    skip: skipReason,
    timeout: _integrationTimeout,
  );

  test('test_stop_node_property_later_commands_are_refused', () async {
    await node.startWithRunner(
      RunnerSettings(
        labels: const <String>['mac'],
        slotCapacity: 1,
        sandbox: const LocalProcessSandbox(),
        cloneUrlTemplate: null,
        passedEnvironment: const <String>[],
      ),
    );
    final StatusView status = await channel.execute(const StatusCommand());

    await stopNode(node.transport);

    expect(status.account, isNull);
    await _expectNodeNotStarted(channel);
  }, skip: skipReason);
}

Future<String?> _readNodeProblem(
  NodeCommandChannel channel,
  NodeCommand<Object?> command,
) async {
  try {
    await channel.execute(command);
  } on NodeCommandFailure catch (failure) {
    return failure.message;
  }
  return null;
}
