import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/node_lifecycle.dart';
import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../data/node_backed/support/host_account_harness.dart'
    show findHostLibrarySkipReason;
import 'support/host_node_rig.dart';
import 'support/local_orchestration_server.dart';
import 'support/no_runner.dart';
import 'support/test_side_node_commands.dart';

const String _deviceName = 'laptop';
const String _workspaceName = 'home';
const int _largestForgetCount = 3;
const Timeout _integrationTimeout = Timeout(Duration(minutes: 3));

void main() {
  final String? skipReason = findHostLibrarySkipReason();
  final HostNodeRig node = HostNodeRig(folderPrefix: 'node_forget_');

  setUp(node.createWorkingDirectory);

  tearDown(() async {
    await stopNode(node.transport);
    node.deleteWorkingDirectory();
  });

  test(
    'test_forget_this_device_property_status_shows_a_new_device',
    () async {
      final Random random = seededRandom(5401);
      final LocalOrchestrationServer server = await node.startServer();
      await node.startWithRunner(const NoRunner());
      final AccountSummary account = await node.channel.execute(
        CreateAccountCommand(
          serverAddress: server.address,
          setupCode: server.readSetupCode(),
          deviceName: _deviceName,
          role: DeviceRole.client,
          workspaceName: _workspaceName,
        ),
      );

      final int forgetCount = 1 + random.nextInt(_largestForgetCount);
      for (int i = 0; i < forgetCount; i += 1) {
        await node.channel.execute(const ForgetThisDeviceCommand());
      }
      final StatusView status = await node.channel.execute(
        const StatusCommand(),
      );

      expect(account.device.name, _deviceName);
      expect(status.account, isNull);
      expect(status.deviceId, isNull);
      expect(status.serverAddress, isNull);
      expect(status.pendingJoin, isNull);
      expect(status.serverReachable, isFalse);
    },
    skip: skipReason,
    timeout: _integrationTimeout,
  );
}
