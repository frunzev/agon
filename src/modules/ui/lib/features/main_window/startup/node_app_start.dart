import 'dart:async';

import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/main_window/notices/api.dart';
import 'package:agent_orchestration/features/main_window/startup/camera_qr_code_scanner.dart';
import 'package:agent_orchestration/features/main_window/startup/desktop_gate_opening.dart';
import 'package:agent_orchestration/features/main_window/startup/first_setup_route.dart';
import 'package:agent_orchestration/features/main_window/startup/hosting_problem.dart';
import 'package:agent_orchestration/features/main_window/startup/local_node_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_start_configuration.dart';
import 'package:agent_orchestration/features/main_window/startup/old_copy.dart';
import 'package:agent_orchestration/features/main_window/startup/platform_runner_presence.dart';
import 'package:agent_orchestration/features/main_window/startup/platform_system_notifications.dart';
import 'package:agent_orchestration/features/main_window/startup/runner_role_follower.dart';
import 'package:agent_orchestration/features/main_window/startup/running_node.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/features/main_window/windows/api.dart';
import 'package:agent_orchestration/shared/background/runner_presence.dart';
import 'package:agent_orchestration/shared/background/system_notifications.dart';
import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_unreachable.dart';
import 'package:agent_orchestration/shared/desktop/platform_computer.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/storage.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';

const FlutterSecureStorage _desktopSecretStorage = FlutterSecureStorage(
  mOptions: MacOsOptions(usesDataProtectionKeychain: false),
);

typedef _NodeOpening = Future<NodeCommandChannel> Function();

final class StartedApp {
  StartedApp({
    required this.dependencies,
    required this.navigation,
    required this.runningNode,
  });

  final AppDependencies dependencies;
  final AppNavigation navigation;
  final RunningNode? runningNode;
  late final AgonSession agonSession = AgonSession(dependencies: dependencies);
  late final MessageFiles popupFiles = MessageFiles(
    attachFile: dependencies.agonRepository.attachFile,
  );
}

Future<StartedApp> startNodeApp() => _openNodeApp(_startNode);

Future<StartedApp> startNodeAppOnOldCopy() {
  return _openNodeApp(() => takeOverOnNode(openLocalNodeChannel()));
}

Future<StartedApp> startNodeAppOnRunningNode() {
  return _openNodeApp(() async => openLocalNodeChannel());
}

Future<StartedApp> _openNodeApp(_NodeOpening openNode) async {
  final AppearanceSetting appearanceSetting = await AppearanceSetting.load(
    const SharedPreferencesAppearanceStore(),
  );
  if (supportsSeveralWindows(defaultTargetPlatform)) {
    TitleBarAppearance(appearanceSetting).start();
  }

  final NodeCommandChannel channel = await openNode();
  final NodeDependencies nodeDependencies = buildNodeDependencies(
    channel: channel,
    clock: const SystemClock(),
    qrCodeScanner: const CameraQrCodeScanner(),
    workspaceChoiceStore: const SharedPreferencesWorkspaceChoiceStore(),
    agonPlacementStore: const SharedPreferencesAgonPlacementStore(),
    agonProgressStore: const SharedPreferencesAgonProgressStore(),
    agentChoiceStore: const SharedPreferencesAgentChoiceStore(),
    appearanceSetting: appearanceSetting,
    runnerPresence: buildPlatformRunnerPresence(defaultTargetPlatform),
    systemNotifications: findPlatformSystemNotifications(
      defaultTargetPlatform,
    ),
    desktopGate: await openDesktopGate(
      computer: findPlatformComputer(defaultTargetPlatform),
      secrets: const SecureSecretStore(storage: _desktopSecretStorage),
    ),
    voice: findPlatformVoice(defaultTargetPlatform),
  );
  return await startAppOnNode(
    channel: channel,
    nodeDependencies: nodeDependencies,
  );
}

Future<StartedApp> startAppOnNode({
  required NodeCommandChannel channel,
  required NodeDependencies nodeDependencies,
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
      savedJoin: status.pendingJoin,
    );
  }
  await _keepRunnerPresence(runnerPresence: runnerPresence, account: account);
  if (!status.serverReachable) {
    throw AppServerUnreachable(silentServerTitle);
  }
  await _synchronize(nodeDependencies);
  final AppNavigation navigation = AppNavigation(
    initialRoute: const SectionRoute(AppSection.tasks),
  );
  _startSystemNotices(nodeDependencies.app, navigation);
  final StartedApp started = StartedApp(
    dependencies: nodeDependencies.app,
    navigation: navigation,
    runningNode: _buildRunningNode(channel, nodeDependencies),
  );
  startBackgroundNodeWork(
    () => started.agonSession.reportAfterRestart(navigation),
  );
  return started;
}

void _startSystemNotices(
  AppDependencies dependencies,
  AppNavigation navigation,
) {
  final SystemNotifications? notifications = dependencies.systemNotifications;
  if (notifications == null) {
    return;
  }

  final SystemNoticeSender sender = SystemNoticeSender(
    notifications: notifications,
    tracker: NoticeTracker(dependencies),
    navigation: navigation,
  );
  sender.start();
}

Future<StartedApp> startNodeAppAsNewDevice() async {
  final NodeCommandChannel channel = await _startNode();
  await executeNodeCommand(channel, const ForgetThisDeviceCommand());
  await _removeRunnerPresence();
  return await startNodeApp();
}

Future<StartedApp> startNodeAppSettingDataAside() async {
  await startLocalNode(
    runner: const DetectedRunnerSettings(),
    otherDeviceData: OtherDeviceData.setAside,
  );
  await _removeRunnerPresence();
  return await startNodeApp();
}

Future<void> _removeRunnerPresence() async {
  final RunnerPresence? runnerPresence = buildPlatformRunnerPresence(
    defaultTargetPlatform,
  );
  if (runnerPresence != null) {
    await runnerPresence.remove();
  }
}

Future<NodeCommandChannel> takeOverOnNode(NodeCommandChannel channel) async {
  await executeNodeCommand(channel, const TakeOverAppServerCommand());
  return channel;
}

Future<OldCopyFinding> findNodeOldCopy() {
  return findOldCopyOnNode(openLocalNodeChannel());
}

Future<OldCopyFinding> findOldCopyOnNode(NodeCommandChannel channel) async {
  final node.ServerHealthView health = await executeNodeCommand(
    channel,
    const RetryServerCommand(),
  );
  final DateTime? savedAt = health.oldCopySavedAt;
  return OldCopyFinding(
    isServerBack: health.reachable,
    oldCopy: savedAt == null
        ? null
        : OldCopy(savedAt: savedAt, seenAt: health.checkedAt),
  );
}

Future<NodeCommandChannel> _startNode() {
  return startLocalNode(
    runner: const DetectedRunnerSettings(),
    otherDeviceData: OtherDeviceData.refuse,
  );
}

Future<void> _synchronize(NodeDependencies nodeDependencies) async {
  await nodeDependencies.synchronization.start();

  final RunnerPresence? runnerPresence = nodeDependencies.app.runnerPresence;
  if (runnerPresence == null) {
    return;
  }
  final RunnerRoleFollower follower = RunnerRoleFollower(
    runnerPresence: runnerPresence,
    deviceRepository: nodeDependencies.app.deviceRepository,
  );
  follower.start();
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
  required node.PendingJoin? savedJoin,
}) {
  final AppNavigation navigation = AppNavigation(
    initialRoute: chooseFirstSetupRoute(
      defaultTargetPlatform,
      savedJoin: savedJoin,
    ),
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
      (node.AccountSummary _) => _synchronize(nodeDependencies),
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
  _startSystemNotices(nodeDependencies.app, navigation);
  return StartedApp(
    dependencies: nodeDependencies.app,
    navigation: navigation,
    runningNode: _buildRunningNode(channel, nodeDependencies),
  );
}
