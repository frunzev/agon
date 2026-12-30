import 'dart:convert';

import 'package:agent_orchestration/shared/data/node_backed.dart';

import '../../../bridge/support/scripted_node_transport.dart';
import 'simulated_node_replies.dart';

final class RecordingFolderNode {
  RecordingFolderNode({
    required this.address,
    required this.defaultBranch,
    required this.hasStartedGit,
  });

  final String address;
  final String defaultBranch;
  final bool hasStartedGit;
  final List<Object?> sentCommands = <Object?>[];

  String answer(String inputJson) {
    sentCommands.add(jsonDecode(inputJson));
    return encodeSuccessReply(<String, Object?>{
      'address': address,
      'default_branch': defaultBranch,
      'has_started_git': hasStartedGit,
    });
  }

  NodeBackedDeviceRepository buildDeviceRepository() {
    return NodeBackedDeviceRepository(channel: buildSimulatedChannel(answer));
  }
}
