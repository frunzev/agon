import 'dart:io';

import 'package:agent_orchestration/app.dart';
import 'package:agent_orchestration/features/main_window/startup/native_library_source.dart';
import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_lifecycle.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup_gate.dart';
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart'
    as node;
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../shared/bridge/support/host_node_files.dart';
import '../../shared/bridge/support/local_orchestration_server.dart';
import '../../shared/bridge/support/no_runner.dart';
import '../../support/app_harness.dart';
import '../../support/gallery_startup.dart';
import '../../support/widget_harness.dart';
import 'hosting_device.dart';
import 'real_stack.dart';
import 'stack_waiting.dart';

const String _problemTitle = 'This device could not start';
const String firstRunChoice = 'Client only';

Future<HostingDevice> hostAndStop() async {
  final HostingDevice device = HostingDevice(
    workingDirectory: Directory.systemTemp.createTempSync('hosting_problem_'),
    appServerPort: await findFreePort(),
    runner: const NoRunner(),
    librarySource: LibraryFile(path: hostLibraryPath()),
  );
  await device.startNodeAgain();
  await device.channel.execute(
    const node.CreateHostedAccountCommand(
      workspaceName: homeWorkspaceName,
      deviceName: appDeviceName,
      role: node.DeviceRole.client,
    ),
  );
  await stopNode(device.transport);
  return device;
}

Widget _buildStartedAppWidget(StartedApp started) {
  return AgentOrchestrationApp(
    dependencies: started.dependencies,
    navigation: started.navigation,
    messengerKey: GlobalKey<ScaffoldMessengerState>(),
    runWindowOpener: null,
  );
}

Future<void> openHostingProblemGate(
  WidgetTester tester,
  HostingDevice device,
) async {
  await openStartupGate(
    tester,
    NodeStartup(
      startApp: device.startApp,
      startAppAsNewDevice: device.startAppAsNewDevice,
      startAppOnOldCopy: device.startApp,
      startAppSettingDataAside: device.startApp,
      startAppOnRunningNode: device.startAppOnRunningNode,
      findOldCopy: findNoOldCopy,
      openNetworkReach: openGalleryNetworkReach,
    ),
  );
  await waitUntilShown(tester, find.text(_problemTitle));
}

Future<void> openStartupGate(WidgetTester tester, NodeStartup startup) async {
  useViewSize(tester, desktopSize);
  startup.start();
  await tester.pumpWidget(
    NodeStartupGate(startup: startup, buildStartedApp: _buildStartedAppWidget),
  );
}

Future<void> closeHostingDevice(
  WidgetTester tester,
  HostingDevice device,
) async {
  for (final NodeDependencies built in device.builtDependencies) {
    await tester.runAsync(built.synchronization.stop);
  }
  await tester.pumpWidget(const SizedBox());
  await waitUntilTrue(
    tester,
    description: 'the app to finish its node commands',
    isReached: () => !device.transport.hasCommandsInFlight,
  );
  await askNode(tester, () => stopNode(device.transport));
  device.workingDirectory.deleteSync(recursive: true);
}
