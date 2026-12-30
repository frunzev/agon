import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/forgotten_device_problem.dart';
import 'package:agent_orchestration/features/main_window/startup/node_lifecycle.dart';
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_failure.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/presentation/problem_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_app_server_refusals.dart';
import '../../support/random_inputs.dart';
import '../data/node_backed/support/host_account_harness.dart'
    show findHostLibrarySkipReason;
import 'support/host_node_rig.dart';
import 'support/no_runner.dart';

const String _noAccountMessage = 'this device has no account yet';
const int _askedCommandCount = 6;
const Timeout _integrationTimeout = Timeout(Duration(minutes: 3));

List<NodeCommand<Object?>> _buildAccountCommands(Random random) {
  return <NodeCommand<Object?>>[
    const ListWorkspacesCommand(),
    const ListDevicesCommand(),
    PollEventsCommand(after: random.nextInt(1000)),
  ];
}

Future<NodeCommandFailure> _readFailure(
  NodeCommandChannel channel,
  NodeCommand<Object?> command,
) async {
  try {
    await channel.execute(command);
  } on NodeCommandFailure catch (failure) {
    return failure;
  }
  throw StateError('$command did not fail on a device without account');
}

void main() {
  final String? skipReason = findHostLibrarySkipReason();
  final HostNodeRig node = HostNodeRig(folderPrefix: 'no_account_');

  setUp(node.createWorkingDirectory);

  tearDown(() async {
    await stopNode(node.transport);
    node.deleteWorkingDirectory();
  });

  test(
    'test_translate_node_failure_property_a_node_without_account_says_so',
    () async {
      final Random random = seededRandom(47661);
      await node.startWithRunner(const NoRunner());

      for (int i = 0; i < _askedCommandCount; i += 1) {
        final NodeCommand<Object?> command = pickOne(
          random,
          _buildAccountCommands(random),
        );

        final NodeCommandFailure failure = await _readFailure(
          node.channel,
          command,
        );
        final Object problem = translateNodeFailure(failure);

        expect(failure.kind, noAccountFailureKind);
        expect(failure.message, _noAccountMessage);
        expect(isForgottenDeviceProblem(problem), isTrue);
        expect(
          describeProblemForPeople(problem),
          describeRefusalAsShown(_noAccountMessage),
        );
      }
    },
    skip: skipReason,
    timeout: _integrationTimeout,
  );
}
