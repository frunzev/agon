import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/agent_catalog_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/agent_catalog_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';

import 'agent_catalog_encoding.dart';
import 'command_shape.dart';
import 'random_agent_choice_json.dart';

const List<CommandShape> agentCatalogCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'agent_catalog',
    argumentFields: <String>{},
    buildCommand: _buildCatalog,
    buildReplyJson: randomAgentCatalogJson,
    encodeReply: _encodeCatalog,
  ),
];

NodeCommand<Object?> _buildCatalog(Random random) {
  return const AgentCatalogCommand();
}

Object? _encodeCatalog(Object? decodedReply) {
  return encodeAgentCatalog(decodedReply! as AgentCatalog);
}
