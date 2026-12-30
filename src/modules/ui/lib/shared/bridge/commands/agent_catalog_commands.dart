import 'package:agent_orchestration/shared/bridge/codecs/agent_catalog_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';

final class AgentCatalogCommand implements NodeCommand<AgentCatalog> {
  const AgentCatalogCommand();

  @override
  String get name => 'agent_catalog';

  @override
  JsonObject get arguments => noArguments;

  @override
  AgentCatalog decodeReply(Object? okValue) => decodeAgentCatalog(okValue);
}
