import 'dart:math';

import 'package:agent_orchestration/bridge/commands/node_command.dart';
import 'package:agent_orchestration/bridge/commands/runner_commands.dart';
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
