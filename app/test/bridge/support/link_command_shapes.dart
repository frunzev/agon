import 'dart:math';

import 'package:agent_orchestration/bridge/commands/network_reach_commands.dart';
import 'package:agent_orchestration/bridge/commands/node_command.dart';
import 'package:agent_orchestration/bridge/commands/runner_commands.dart';
import 'package:agent_orchestration/data/models/network_reach.dart';
import 'package:agent_orchestration/data/models/runner.dart';

import '../../support/random_inputs.dart';
import 'command_shape.dart';
import 'node_wire_names.dart';
import 'random_typed_values.dart';

const List<CommandShape> linkCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'runner_link',
    argumentFields: <String>{'device_id'},
    buildCommand: _buildRunnerLink,
    buildReplyJson: _randomRunnerLinkJson,
    encodeReply: _encodeRunnerLink,
  ),
  CommandShape(
    commandName: 'network_reach',
    argumentFields: <String>{},
    buildCommand: _buildNetworkReach,
    buildReplyJson: _randomNetworkReachJson,
    encodeReply: _encodeNetworkReach,
  ),
  CommandShape(
    commandName: 'choose_network_reach',
    argumentFields: <String>{'reach'},
    buildCommand: _buildChooseNetworkReach,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
];

NodeCommand<Object?> _buildRunnerLink(Random random) {
  return RunnerLinkCommand(deviceId: randomDeviceId(random));
}

Object? _randomRunnerLinkJson(Random random) {
  return pickOne(random, nodeRunnerLinks);
}

Object? _encodeRunnerLink(Object? decodedReply) {
  return (decodedReply! as RunnerLink).wireName;
}

NodeCommand<Object?> _buildNetworkReach(Random random) {
  return const NetworkReachCommand();
}

NodeCommand<Object?> _buildChooseNetworkReach(Random random) {
  return ChooseNetworkReachCommand(
    reach: pickOne(random, NetworkReach.values),
  );
}

Object? _randomNetworkReachJson(Random random) {
  return pickOne(random, nodeNetworkReaches);
}

Object? _encodeNetworkReach(Object? decodedReply) {
  return (decodedReply! as NetworkReach).wireName;
}
