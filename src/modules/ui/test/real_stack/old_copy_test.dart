import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/native_library_source.dart';
import 'package:agent_orchestration/features/main_window/startup/node_lifecycle.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/features/main_window/startup/use_old_copy_dialog.dart';
import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/server_group_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/project_commands.dart'
    as node;
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:flutter_test/flutter_test.dart';

import '../shared/bridge/support/host_node_files.dart';
import '../shared/bridge/support/local_orchestration_server.dart';
import '../shared/bridge/support/no_runner.dart';
import '../support/random_inputs.dart';
import 'support/client_node_process.dart';
import 'support/hosting_device.dart';
import 'support/hosting_device_gate.dart';
import 'support/real_stack.dart';
import 'support/runner_device.dart';
import 'support/runner_node_process.dart';
import 'support/stack_navigation.dart';
import 'support/stack_waiting.dart';
import 'support/stack_workspaces.dart';

const String _hostName = 'studio-mac';
const String _projectsTitle = 'Projects';
const int _nameNumbers = 100000;

typedef _CopyKeeper = ({HostingDevice device, RunnerNodeProcess hostNode});

Future<_CopyKeeper> _startCopyKeeper({
  required String workspaceName,
  required String projectName,
}) async {
  final Directory workingDirectory = Directory.systemTemp.createTempSync(
    'old_copy_',
  );
  final RunnerNodeProcess hostNode = await startClientNode(
    parentDirectory: workingDirectory,
    deviceName: _hostName,
  );
  final node.AccountSummary account = await hostNode.execute(
    node.CreateHostedAccountCommand(
      workspaceName: workspaceName,
      deviceName: _hostName,
      role: node.DeviceRole.client,
    ),
  );
  await hostNode.execute(
    node.CreateProjectCommand(
      workspaceId: account.workspaces.single.id,
      projectName: projectName,
      repositories: const <node.Repository>[
        node.Repository(
          address: localRepositoryAddress,
          defaultBranch: 'main',
          agentAccess: node.AgentAccess.readOnly,
        ),
      ],
      approvalPolicy: null,
    ),
  );

  final HostingDevice device = HostingDevice(
    workingDirectory: workingDirectory,
    appServerPort: await findFreePort(),
    runner: const NoRunner(),
    librarySource: LibraryFile(path: hostLibraryPath()),
  );
  await device.startNodeAgain();
  await pairClientDevice(
    askHost: hostNode.execute,
    askJoining: device.channel.execute,
    joiningName: appDeviceName,
    workspaceId: account.workspaces.single.id,
  );
  await device.channel.execute(const node.StartServerBackupCommand());
  return (device: device, hostNode: hostNode);
}

Future<bool> _holdsWholeCopy(HostingDevice device) async {
  final node.StatusView status = await device.readStatus();
  for (final node.AppServerView server in status.appServers.servers) {
    if (server.deviceId == status.deviceId) {
      return server.copy?.changesBehind == 0;
    }
  }
  return false;
}

Future<node.ThisDeviceStanding> _readStanding(HostingDevice device) async {
  final node.StatusView status = await device.readStatus();
  return status.appServers.thisDevice;
}

Future<void> _answerCopyQuestion(WidgetTester tester, String answer) async {
  await tapAndWait(
    tester,
    find.text(useOldCopyLabel),
    expected: find.text(useOldCopyQuestion),
  );
  await tapWhenShown(
    tester,
    find.descendant(of: find.byType(AppDialog), matching: find.text(answer)),
  );
  await waitUntilGone(tester, find.text(useOldCopyQuestion));
}

void main() {
  testWidgets(
    'test_old_copy_property_only_the_user_makes_it_the_app_server',
    (WidgetTester tester) async {
      final Random random = seededRandom(8101);
      final String workspaceName = 'space-${random.nextInt(_nameNumbers)}';
      final String projectName = 'project-${random.nextInt(_nameNumbers)}';
      final _CopyKeeper keeper = await askNode(
        tester,
        () => _startCopyKeeper(
          workspaceName: workspaceName,
          projectName: projectName,
        ),
      );
      final HostingDevice device = keeper.device;
      await waitUntilNodeAgrees(
        tester,
        description: 'the whole copy on this device',
        check: () => _holdsWholeCopy(device),
      );
      await askNode(tester, () => stopNode(device.transport));
      await askNode(tester, keeper.hostNode.stop);

      await openStartupGate(
        tester,
        NodeStartup(
          startApp: device.startApp,
          startAppAsNewDevice: device.startAppAsNewDevice,
          startAppOnOldCopy: device.startAppOnOldCopy,
          startAppSettingDataAside: device.startApp,
          startAppOnRunningNode: device.startAppOnRunningNode,
          findOldCopy: device.findOldCopy,
          openNetworkReach: device.openNetworkReach,
        ),
      );
      await waitUntilShown(tester, find.text(silentServerTitle));
      await _answerCopyQuestion(tester, keepWaitingLabel);
      expect(find.text(silentServerTitle), findsOneWidget);
      expect(
        await askNode(tester, () => _readStanding(device)),
        node.ThisDeviceStanding.backup,
      );

      await _answerCopyQuestion(tester, useOldCopyLabel);
      await waitUntilShown(tester, findRailWorkspaceName(workspaceName));
      await openRailSection(
        tester,
        label: _projectsTitle,
        pageTitle: _projectsTitle,
      );
      await waitUntilShown(tester, find.text(projectName));
      expect(
        await askNode(tester, () => _readStanding(device)),
        node.ThisDeviceStanding.active,
      );
      await closeHostingDevice(tester, device);
    },
    skip: findRealStackSkipReason() != null,
    timeout: realStackTimeout,
  );
}
