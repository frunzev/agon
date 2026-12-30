import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/agon_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';

import '../../../support/random_inputs.dart';
import 'command_shape.dart';
import 'node_json_primitives.dart';
import 'random_agent_choice_json.dart';
import 'random_catalog_json.dart';
import 'random_typed_values.dart';

const List<CommandShape> agonCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'find_agon_chat',
    argumentFields: <String>{},
    buildCommand: _buildFindAgonChat,
    buildReplyJson: _randomFoundChatJson,
    encodeReply: _encodeFoundChat,
  ),
  CommandShape(
    commandName: 'start_agon_chat',
    argumentFields: <String>{'workspace_id', 'message', 'choice', 'runs_on'},
    buildCommand: _buildStartAgonChat,
    buildReplyJson: _randomFoundChatJson,
    encodeReply: _encodeFoundChat,
  ),
];

NodeCommand<Object?> _buildFindAgonChat(Random random) {
  return const FindAgonChatCommand();
}

NodeCommand<Object?> _buildStartAgonChat(Random random) {
  return StartAgonChatCommand(
    workspaceId: randomWorkspaceId(random),
    message: randomText(random),
    choice: randomAgentChoice(random),
    runsOn: decodeRunnerTarget(randomRunnerTargetJson(random)),
  );
}

Object? _randomFoundChatJson(Random random) {
  if (random.nextBool()) {
    return null;
  }
  return <String, Object?>{
    'workspace_id': randomUuidText(random),
    'run_id': randomUuidText(random),
    'first_message': randomText(random),
    'choice': randomAgentChoiceJson(random),
    'runs_on': randomRunnerTargetJson(random),
  };
}

Object? _encodeFoundChat(Object? decodedReply) {
  return (decodedReply as AgonChatView?)?.toJson();
}
