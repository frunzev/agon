import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/app_build_mode.dart';
import 'package:agent_orchestration/features/main_window/startup/identity_store_choice.dart';
import 'package:agent_orchestration/features/main_window/startup/native_library_source.dart';
import 'package:agent_orchestration/features/main_window/startup/native_node_transport.dart';
import 'package:agent_orchestration/features/main_window/startup/node_lifecycle.dart';
import 'package:agent_orchestration/features/main_window/startup/node_start_configuration.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_failure.dart';
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/network_reach_repository.dart';
import 'package:agent_orchestration/shared/storage.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:path_provider/path_provider.dart';

const String _nodeDataFolderName = 'node';

NodeCommandChannel openLocalNodeChannel() {
  return NodeCommandChannel(
    transport: NativeNodeTransport(
      source: chooseBundledLibrarySource(Platform.operatingSystem),
    ),
  );
}

NetworkReachRepository openNodeNetworkReach() {
  return NodeBackedNetworkReachRepository(channel: openLocalNodeChannel());
}

Future<NodeCommandChannel> startLocalNode({
  required RunnerChoice runner,
  required OtherDeviceData otherDeviceData,
}) async {
  final NodeCommandChannel channel = openLocalNodeChannel();
  final Directory supportFolder = await getApplicationSupportDirectory();
  final IdentityStoreSettings identityStore = await chooseIdentityStore(
    operatingSystem: Platform.operatingSystem,
    buildMode: readAppBuildMode(),
    secrets: const SecureSecretStore(storage: FlutterSecureStorage()),
    random: Random.secure(),
  );
  final NodeStartConfiguration configuration = NodeStartConfiguration(
    dataDirectory:
        '${supportFolder.path}${Platform.pathSeparator}$_nodeDataFolderName',
    identityStore: identityStore,
    runner: runner,
    otherDeviceData: otherDeviceData,
  );

  try {
    await startNode(
      transport: channel.transport,
      configuration: configuration,
    );
  } on NodeCommandFailure catch (failure, stackTrace) {
    Error.throwWithStackTrace(translateNodeFailure(failure), stackTrace);
  }
  return channel;
}
