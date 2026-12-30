import 'dart:math';

import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';

import '../../../../support/random_inputs.dart';
import '../../support/all_command_shapes.dart';
import '../../support/command_shape.dart';

typedef CommandExchange = ({
  CommandShape shape,
  NodeCommand<Object?> command,
  Object? replyJson,
});

CommandExchange randomCommandExchange(Random random) {
  final CommandShape shape = pickOne(random, allCommandShapes);
  final NodeCommand<Object?> command = shape.buildCommand(random);
  final Object? replyJson = shape.buildReplyJson(random);
  return (shape: shape, command: command, replyJson: replyJson);
}
