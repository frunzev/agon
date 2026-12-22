import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/app.dart';
import 'package:agent_orchestration/bridge/codecs/account_values.dart' as node;
import 'package:agent_orchestration/bridge/codecs/device_values.dart' as node;
import 'package:agent_orchestration/bridge/commands/account_commands.dart'
    as node;
import 'package:agent_orchestration/bridge/native/native_library_source.dart';
import 'package:agent_orchestration/bridge/native/native_node_transport.dart';
import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/bridge/node/node_lifecycle.dart';
import 'package:agent_orchestration/bridge/node/node_start_configuration.dart';
import 'package:agent_orchestration/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/startup/node_app_start.dart';
import 'package:agent_orchestration/startup/node_startup.dart';
import 'package:agent_orchestration/startup/node_startup_gate.dart';

import '../../bridge/node/support/peer_relay_choices.dart';
import '../../bridge/support/host_node_files.dart';
import '../../bridge/support/local_orchestration_server.dart';
import '../../support/app_harness.dart';
import '../../support/fixed_folder_picker.dart';
import '../../support/fixed_qr_code_scanner.dart';
import '../../support/memory_device_role_store.dart';
import '../../support/memory_workspace_choice_store.dart';
import '../../support/widget_harness.dart';
import 'counting_node_transport.dart';
import 'real_stack.dart';
import 'stack_waiting.dart';

const String _hostedRecordName = 'hosted-app-server.json';
const String _problemTitle = 'This device could not start';
const String firstRunChoice = 'Client only';

final class HostingDevice {
  HostingDevice({required this.workingDirectory, required this.appServerPort})
    : transport = CountingNodeTransport(
        transport: NativeNodeTransport(
          source: LibraryFile(path: hostLibraryPath()),
        ),
      );

  final Directory workingDirectory;
  final int appServerPort;
  final CountingNodeTransport transport;
  final List<NodeDependencies> builtDependencies = <NodeDependencies>[];

  NodeCommandChannel get channel => NodeCommandChannel(transport: transport);

  File get hostedRecord {
    return File('${workingDirectory.path}/node/$_hostedRecordName');
  }

  File deviceRecord(String recordName) {
    return File('${workingDirectory.path}/node/$recordName');
  }

  Future<void> startNodeAgain() {
    return startNode(
      transport: transport,
      configuration: NodeStartConfiguration(
        dataDirectory: '${workingDirectory.path}/node',
        identityStore: const FileIdentityStore(),
        runner: const NoRunner(),
        peerRelay: const DisabledPeerRelay(),
        appServerPort: appServerPort,
      ),
    );
  }

  Future<StartedApp> startApp() async {
    await startNodeAgain();
    final NodeDependencies nodeDependencies = buildNodeDependencies(
      channel: channel,
      clock: const SystemClock(),
      qrCodeScanner: FixedQrCodeScanner(null),
      folderPicker: FixedFolderPicker(null),
      workspaceChoiceStore: MemoryWorkspaceChoiceStore(
        chosenWorkspaceId: null,
      ),
      runnerPresence: null,
    );
    builtDependencies.add(nodeDependencies);
    return await startAppOnNode(
      channel: channel,
      nodeDependencies: nodeDependencies,
      roleStore: MemoryDeviceRoleStore(),
    );
  }

  Future<StartedApp> startAppAsNewDevice() async {
    await startNodeAgain();
    await executeNodeCommand(channel, const node.ForgetThisDeviceCommand());
    return await startApp();
  }

  Future<node.StatusView> readStatus() {
    return executeNodeCommand(channel, const node.StatusCommand());
  }
}

Future<HostingDevice> hostAndStop() async {
  final HostingDevice device = HostingDevice(
    workingDirectory: Directory.systemTemp.createTempSync('hosting_problem_'),
    appServerPort: await findFreePort(),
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
  final NodeStartup startup = NodeStartup(
    startApp: device.startApp,
    startAppAsNewDevice: device.startAppAsNewDevice,
  );
  useViewSize(tester, desktopSize);
  startup.start();
  await tester.pumpWidget(
    NodeStartupGate(startup: startup, buildStartedApp: _buildStartedAppWidget),
  );
  await waitUntilShown(tester, find.text(_problemTitle));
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
