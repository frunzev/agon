import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';

import '../../../../support/random_inputs.dart';
import '../../support/command_shape.dart';

typedef ReplyObjectBuilder = JsonObject Function(Random random);

typedef CommandReply = ({NodeCommand<Object?> command, JsonObject replyJson});

typedef CommandReplyCheck = void Function(Random random, CommandReply reply);

void checkEachCommandReply({
  required int seed,
  required CommandShape shape,
  required ReplyObjectBuilder buildReplyObject,
  required CommandReplyCheck check,
}) {
  final Random random = seededRandom(seed);

  for (int i = 0; i < propertyIterations; i += 1) {
    final NodeCommand<Object?> command = shape.buildCommand(random);
    final JsonObject replyJson = buildReplyObject(random);
    check(random, (command: command, replyJson: replyJson));
  }
}

void checkEachDecodedShapeReply({
  required int seed,
  required CommandShape shape,
  required CommandReplyCheck check,
}) {
  checkEachCommandReply(
    seed: seed,
    shape: shape,
    buildReplyObject: (Random random) =>
        decodeObject(shape.buildReplyJson(random)),
    check: check,
  );
}
