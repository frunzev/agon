import 'dart:io';

import 'package:agent_orchestration/features/main_window/startup/native_library_source.dart';
import 'package:agent_orchestration/features/main_window/startup/native_node_transport.dart';
import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_start_configuration.dart';
import 'package:agent_orchestration/features/main_window/startup/old_copy.dart';
import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_failure.dart';
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/network_reach_repository.dart';

import '../../shared/bridge/support/own_computer_node.dart';
import '../../shared/data/node_backed/support/node_dependencies_building.dart';
import '../../support/fixed_qr_code_scanner.dart';
import 'counting_node_transport.dart';
import 'file_agon_progress_store.dart';

const String _hostedRecordName = 'hosted-app-server.json';
const String _agonProgressRecordName = 'agon-progress.json';

final class HostingDevice {
  HostingDevice({
    required this.workingDirectory,
    required this.appServerPort,
    required this.runner,
    required NativeLibrarySource librarySource,
  }) : transport = CountingNodeTransport(
         transport: NativeNodeTransport(source: librarySource),
       );

  final Directory workingDirectory;
  final int appServerPort;
  final RunnerChoice runner;
  final CountingNodeTransport transport;
  final List<NodeDependencies> builtDependencies = <NodeDependencies>[];

  NodeCommandChannel get channel => NodeCommandChannel(transport: transport);

  File get hostedRecord {
    return File('${workingDirectory.path}/node/$_hostedRecordName');
  }

  File deviceRecord(String recordName) {
    return File('${workingDirectory.path}/node/$recordName');
  }

  Future<void> startNodeAgain({
    OtherDeviceData otherDeviceData = OtherDeviceData.refuse,
  }) async {
    final NodeStartConfiguration configuration = NodeStartConfiguration(
      dataDirectory: '${workingDirectory.path}/node',
      identityStore: const HardwareOrFileIdentityStore(),
      runner: runner,
      appServerPort: appServerPort,
      otherDeviceData: otherDeviceData,
    );

    try {
      await startNodeOnThisComputer(
        transport: transport,
        configuration: configuration,
      );
    } on NodeCommandFailure catch (failure, stackTrace) {
      Error.throwWithStackTrace(translateNodeFailure(failure), stackTrace);
    }
  }

  Future<StartedApp> startApp() async {
    await startNodeAgain();
    return await startAppOnRunningNode();
  }

  Future<StartedApp> startAppOnRunningNode() async {
    final NodeDependencies nodeDependencies = buildDependenciesWith(
      channel,
      (
        clock: const SystemClock(),
        qrCodeScanner: FixedQrCodeScanner(null),
        runnerPresence: null,
      ),
      agonProgressStore: FileAgonProgressStore(
        File('${workingDirectory.path}/$_agonProgressRecordName'),
      ),
    );
    builtDependencies.add(nodeDependencies);
    return await startAppOnNode(
      channel: channel,
      nodeDependencies: nodeDependencies,
    );
  }

  Future<StartedApp> startAppAsNewDevice() async {
    await startNodeAgain();
    await executeNodeCommand(channel, const node.ForgetThisDeviceCommand());
    return await startApp();
  }

  Future<StartedApp> startAppSettingDataAside() async {
    await startNodeAgain(otherDeviceData: OtherDeviceData.setAside);
    return await startAppOnRunningNode();
  }

  Future<StartedApp> startAppOnOldCopy() async {
    await takeOverOnNode(channel);
    return await startAppOnRunningNode();
  }

  Future<OldCopyFinding> findOldCopy() => findOldCopyOnNode(channel);

  NetworkReachRepository openNetworkReach() {
    return NodeBackedNetworkReachRepository(channel: channel);
  }

  Future<node.StatusView> readStatus() {
    return executeNodeCommand(channel, const node.StatusCommand());
  }
}
