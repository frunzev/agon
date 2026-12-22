import 'dart:async';

import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/background/platform_runner_presence.dart';
import 'package:agent_orchestration/background/runner_presence.dart';
import 'package:agent_orchestration/bridge/codecs/account_values.dart' as node;
import 'package:agent_orchestration/bridge/commands/account_commands.dart';
import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/folders/folder_picker_choice.dart';
import 'package:agent_orchestration/scanning/camera_qr_code_scanner.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/startup/device_role_store.dart';
import 'package:agent_orchestration/startup/first_setup_route.dart';
import 'package:agent_orchestration/startup/hosting_problem.dart';
import 'package:agent_orchestration/startup/local_node_start.dart';
import 'package:agent_orchestration/startup/runner_choice_for_role.dart';
import 'package:agent_orchestration/startup/running_node.dart';
import 'package:agent_orchestration/storage.dart';

const SharedPreferencesDeviceRoleStore _deviceRoleStore =
    SharedPreferencesDeviceRoleStore();

final class StartedApp {
  const StartedApp({
    required this.dependencies,
    required this.navigation,
    required this.runningNode,
  });

  final AppDependencies dependencies;
  final AppNavigation navigation;
  final RunningNode? runningNode;
}

Future<StartedApp> startNodeApp() async {
  final NodeCommandChannel channel = await _startLocalNodeForRememberedRole();
  final NodeDependencies nodeDependencies = buildNodeDependencies(
    channel: channel,
    clock: const SystemClock(),
    qrCodeScanner: const CameraQrCodeScanner(),
    folderPicker: buildPlatformFolderPicker(defaultTargetPlatform),
    workspaceChoiceStore: const SharedPreferencesWorkspaceChoiceStore(),
    runnerPresence: buildPlatformRunnerPresence(defaultTargetPlatform),
  );
  return await startAppOnNode(
    channel: channel,
    nodeDependencies: nodeDependencies,
    roleStore: _deviceRoleStore,
  );
}

Future<StartedApp> startAppOnNode({
  required NodeCommandChannel channel,
  required NodeDependencies nodeDependencies,
  required DeviceRoleStore roleStore,
}) async {
  final RunnerPresence? runnerPresence = nodeDependencies.app.runnerPresence;

  final node.StatusView status = await executeNodeCommand(
    channel,
    const StatusCommand(),
  );

  final String? hostingProblem = status.hostingProblem;
  if (hostingProblem != null) {
    throw HostingProblem(hostingProblem, kind: status.hostingProblemKind);
  }

  final node.AccountSummary? account = status.account;
  if (account == null) {
    return _startSetup(
      channel: channel,
      nodeDependencies: nodeDependencies,
      runnerPresence: runnerPresence,
    );
  }
  await roleStore.rememberRole(account.device.role);
  await _keepRunnerPresence(runnerPresence: runnerPresence, account: account);
  await nodeDependencies.synchronization.start();
  return StartedApp(
    dependencies: nodeDependencies.app,
    navigation: AppNavigation(
      initialRoute: const SectionRoute(AppSection.tasks),
    ),
    runningNode: _buildRunningNode(channel, nodeDependencies),
  );
}

Future<StartedApp> startNodeAppAsNewDevice() async {
  await _deviceRoleStore.forgetRole();
  final NodeCommandChannel channel = await _startLocalNodeForRememberedRole();
  await executeNodeCommand(channel, const ForgetThisDeviceCommand());

  final RunnerPresence? runnerPresence = buildPlatformRunnerPresence(
    defaultTargetPlatform,
  );
  if (runnerPresence != null) {
    await runnerPresence.remove();
  }
  return await startNodeApp();
}

Future<NodeCommandChannel> _startLocalNodeForRememberedRole() async {
  final DeviceRole? rememberedRole = await _deviceRoleStore
      .readRememberedRole();
  final RunnerChoice runner = chooseRunnerForRole(rememberedRole);
  return await startLocalNode(runner: runner);
}

RunningNode _buildRunningNode(
  NodeCommandChannel channel,
  NodeDependencies nodeDependencies,
) {
  return RunningNode(
    transport: channel.transport,
    synchronization: nodeDependencies.synchronization,
  );
}

Future<void> _keepRunnerPresence({
  required RunnerPresence? runnerPresence,
  required node.AccountSummary account,
}) async {
  if (runnerPresence == null) {
    return;
  }

  final DeviceRole role = account.device.role;
  await runnerPresence.keepForRole(role);
}

StartedApp _startSetup({
  required NodeCommandChannel channel,
  required NodeDependencies nodeDependencies,
  required RunnerPresence? runnerPresence,
}) {
  final AppNavigation navigation = AppNavigation(
    initialRoute: chooseFirstSetupRoute(defaultTargetPlatform),
  );
  final AccountArrival arrival = AccountArrival(
    channel: channel,
    accountSignals: Listenable.merge(<Listenable>[
      nodeDependencies.app.pairingRepository,
      navigation,
    ]),
  );
  final Future<node.AccountSummary> accountArrival = arrival.waitForAccount();

  unawaited(
    accountArrival.then(
      (node.AccountSummary _) => nodeDependencies.synchronization.start(),
    ),
  );
  unawaited(
    accountArrival.then(
      (node.AccountSummary account) => _keepRunnerPresence(
        runnerPresence: runnerPresence,
        account: account,
      ),
    ),
  );
  return StartedApp(
    dependencies: nodeDependencies.app,
    navigation: navigation,
    runningNode: _buildRunningNode(channel, nodeDependencies),
  );
}
