import 'dart:io';

import 'package:agent_orchestration/features/main_window/startup/native_library_source.dart';
import 'package:agent_orchestration/features/main_window/startup/native_node_transport.dart';
import 'package:agent_orchestration/features/main_window/startup/node_start_configuration.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart';
import 'package:flutter_test/flutter_test.dart';

import 'host_node_files.dart';
import 'local_orchestration_server.dart';
import 'own_computer_node.dart';

final class HostNodeRig {
  HostNodeRig({required this.folderPrefix})
    : transport = NativeNodeTransport(
        source: LibraryFile(path: hostLibraryPath()),
      );

  final String folderPrefix;
  final NativeNodeTransport transport;
  late Directory _workingDirectory;

  NodeCommandChannel get channel => NodeCommandChannel(transport: transport);

  void createWorkingDirectory() {
    _workingDirectory = Directory.systemTemp.createTempSync(folderPrefix);
  }

  void deleteWorkingDirectory() {
    _workingDirectory.deleteSync(recursive: true);
  }

  Future<void> startWithRunner(RunnerChoice runner) {
    return startNodeOnThisComputer(
      transport: transport,
      configuration: NodeStartConfiguration(
        dataDirectory: '${_workingDirectory.path}/node',
        identityStore: const HardwareOrFileIdentityStore(),
        runner: runner,
      ),
    );
  }

  Future<LocalOrchestrationServer> startServer() async {
    final Directory serverDirectory = Directory(
      '${_workingDirectory.path}/server',
    )..createSync();
    final LocalOrchestrationServer server =
        await LocalOrchestrationServer.start(
          programPath: serverProgramPath(),
          dataDirectory: serverDirectory,
        );
    addTearDown(server.stop);
    return server;
  }
}
