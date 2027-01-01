import 'dart:io';

import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/devices/api.dart';
import 'package:agent_orchestration/features/main_window/settings/api.dart';
import 'package:agent_orchestration/features/workspaces/api.dart';
import 'package:agent_orchestration/shared/background/runner_presence.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_repository.dart';
import 'package:agent_orchestration/shared/data/rules/setup_input_rules.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';

Widget buildSettingsScreen(AppDependencies dependencies) {
  return WorkspaceSettingsScreen(dependencies: dependencies);
}

Widget buildRunnerDetailScreen({
  required RunnerDetailRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  final RunnerPresence? runnerPresence = dependencies.runnerPresence;

  return RunnerDetailScreen(
    deviceId: route.deviceId,
    runnerRepository: dependencies.runnerRepository,
    agentLoginRepository: dependencies.agentLoginRepository,
    deviceRepository: dependencies.deviceRepository,
    workspaceRepository: dependencies.workspaceRepository,
    taskRepository: dependencies.taskRepository,
    jobRepository: dependencies.jobRepository,
    workflowRepository: dependencies.workflowRepository,
    clock: dependencies.clock,
    navigation: navigation,
    ownSettings: <Widget>[
      ComputerPermissionsSection(
        computerPermissionRepository:
            dependencies.computerPermissionRepository,
      ),
      ConnectionsSection(
        runners: const <Runner>[],
        networkReachRepository: dependencies.networkReachRepository,
      ),
      if (runnerPresence != null)
        StartAtLoginSection(runnerPresence: runnerPresence),
    ],
  );
}

Widget buildDevicesScreen({
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return DevicesScreen(
    deviceRepository: dependencies.deviceRepository,
    runnerRepository: dependencies.runnerRepository,
    pairingRepository: dependencies.pairingRepository,
    workspaceRepository: dependencies.workspaceRepository,
    projectRepository: dependencies.projectRepository,
    jobRepository: dependencies.jobRepository,
    clock: dependencies.clock,
    navigation: navigation,
  );
}

Widget buildPairingCodeScreen({
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return PairingCodeScreen(
    pairingRepository: dependencies.pairingRepository,
    clock: dependencies.clock,
    navigation: navigation,
  );
}

Widget buildPairingApprovalScreen({
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return PairingApprovalScreen(
    pairingRepository: dependencies.pairingRepository,
    deviceRepository: dependencies.deviceRepository,
    workspaceRepository: dependencies.workspaceRepository,
    navigation: navigation,
  );
}

Widget buildSetupScreen({
  required SetupRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  final String deviceKind = describeThisDeviceKind(defaultTargetPlatform);
  final String deviceName = suggestDeviceName(Platform.localHostname);

  switch (route) {
    case SetupRoleRoute():
      return SetupRoleScreen(
        deviceKind: deviceKind,
        roles: listSetupRoles(defaultTargetPlatform),
        navigation: navigation,
      );
    case PairingCodeEntryRoute():
      return PairingCodeEntryScreen(
        role: route.role,
        continuesSavedJoin: route.continuesSavedJoin,
        deviceKind: deviceKind,
        deviceName: deviceName,
        scanner: canScanQrCodes(defaultTargetPlatform)
            ? dependencies.qrCodeScanner
            : null,
        hostAppServer: _offerServerHosting(
          pairingRepository: dependencies.pairingRepository,
          deviceName: deviceName,
          role: route.role,
        ),
        pairingRepository: dependencies.pairingRepository,
        networkReachRepository: dependencies.networkReachRepository,
        navigation: navigation,
      );
    case PairingDoneRoute():
      return PairingDoneScreen(
        outcome: route.outcome,
        deviceKind: deviceKind,
        trayName: describeTrayName(defaultTargetPlatform),
        navigation: navigation,
      );
  }
}

HostAppServer? _offerServerHosting({
  required PairingRepository pairingRepository,
  required String deviceName,
  required DeviceRole role,
}) {
  final bool canHost = canHostAppServer(
    platform: defaultTargetPlatform,
    role: role,
  );
  if (!canHost) {
    return null;
  }
  return () => pairingRepository.createHostedAccount(
    workspaceName: firstWorkspaceName,
    deviceName: deviceName,
    role: role,
  );
}
