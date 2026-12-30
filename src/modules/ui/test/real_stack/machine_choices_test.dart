import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart'
    as node;
import 'package:flutter_test/flutter_test.dart';

import 'support/client_node_process.dart';
import 'support/real_stack.dart';
import 'support/runner_node_process.dart';
import 'support/stack_node_reads.dart';
import 'support/stack_waiting.dart';

const String _machineName = 'studio-mac';

typedef _StackWithMachine = ({RealStack stack, RunnerNodeProcess machine});

Future<_StackWithMachine> _openWithPairedMachine(WidgetTester tester) async {
  final RealStack stack = await RealStack.openWithHostedAccount(tester);
  final RunnerNodeProcess machine = await askNode(
    tester,
    () => startClientNode(
      parentDirectory: stack.workingDirectory,
      deviceName: _machineName,
    ),
  );
  await askNode(
    tester,
    () => pairClientDevice(
      askHost: stack.channel.execute,
      askJoining: machine.execute,
      joiningName: _machineName,
      workspaceId: stack.homeWorkspaceId,
    ),
  );
  return (stack: stack, machine: machine);
}

Future<node.DeviceView> _readMachine(WidgetTester tester, RealStack stack) {
  return askNode(
    tester,
    () => fetchNodeDevice(stack: stack, deviceName: _machineName),
  );
}

Future<void> _waitForBackup(
  WidgetTester tester, {
  required RunnerNodeProcess machine,
  required bool isKept,
}) {
  return waitUntilNodeAgrees(
    tester,
    description: 'a kept backup to be $isKept',
    check: () async {
      final node.StatusView status = await machine.execute(
        const node.StatusCommand(),
      );
      return (status.hostedServerAddress != null) == isKept;
    },
  );
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_change_role_property_the_node_keeps_the_chosen_role',
    (WidgetTester tester) async {
      final (:RealStack stack, machine: _) = await _openWithPairedMachine(
        tester,
      );
      final node.DeviceView machine = await _readMachine(tester, stack);
      expect(machine.device.role, node.DeviceRole.client);

      for (final node.DeviceRole role in <node.DeviceRole>[
        node.DeviceRole.clientAndRunner,
        node.DeviceRole.client,
      ]) {
        await askNode(
          tester,
          () => stack.dependencies.deviceRepository.changeDeviceRole(
            machine.device.id,
            role,
          ),
        );

        final node.DeviceView kept = await _readMachine(tester, stack);
        expect(kept.device.role, role);
      }
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_backup_choice_property_the_machine_follows_the_app',
    (WidgetTester tester) async {
      final (:RealStack stack, :RunnerNodeProcess machine) =
          await _openWithPairedMachine(tester);
      final node.DeviceView view = await _readMachine(tester, stack);
      await _waitForBackup(tester, machine: machine, isKept: false);

      await askNode(
        tester,
        () => stack.dependencies.workspaceRepository.requestServerBackup(
          view.device.id,
        ),
      );
      await _waitForBackup(tester, machine: machine, isKept: true);

      await askNode(
        tester,
        () => stack.dependencies.workspaceRepository.withdrawServerBackup(
          view.device.id,
        ),
      );
      await _waitForBackup(tester, machine: machine, isKept: false);

      await askNode(
        tester,
        () => machine.execute(const node.StartServerBackupCommand()),
      );
      await _waitForBackup(tester, machine: machine, isKept: true);
      await askNode(
        tester,
        () => machine.execute(const node.StopServerBackupCommand()),
      );
      await _waitForBackup(tester, machine: machine, isKept: false);
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
