import 'dart:math';

import 'package:agent_orchestration/bridge/commands/agon_commands.dart';
import 'package:agent_orchestration/bridge/commands/node_command.dart';

import '../../support/random_inputs.dart';
import 'command_shape.dart';
import 'node_json_primitives.dart';
import 'random_typed_values.dart';

const List<CommandShape> agonCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'find_agon_chat',
    argumentFields: <String>{'workspace_id'},
    buildCommand: _buildFindAgonChat,
    buildReplyJson: _randomFoundChatJson,
    encodeReply: _encodeFoundChat,
  ),
  CommandShape(
    commandName: 'start_agon_chat',
    argumentFields: <String>{'workspace_id', 'message'},
    buildCommand: _buildStartAgonChat,
    buildReplyJson: _randomFoundChatJson,
    encodeReply: _encodeFoundChat,
  ),
];

NodeCommand<Object?> _buildFindAgonChat(Random random) {
  return FindAgonChatCommand(workspaceId: randomWorkspaceId(random));
}

NodeCommand<Object?> _buildStartAgonChat(Random random) {
  return StartAgonChatCommand(
    workspaceId: randomWorkspaceId(random),
    message: randomText(random),
  );
}

Object? _randomFoundChatJson(Random random) {
  if (random.nextBool()) {
    return null;
  }
  return <String, Object?>{
    'run_id': randomUuidText(random),
    'first_message': randomText(random),
  };
}

Object? _encodeFoundChat(Object? decodedReply) {
  return (decodedReply as AgonChatView?)?.toJson();
}
