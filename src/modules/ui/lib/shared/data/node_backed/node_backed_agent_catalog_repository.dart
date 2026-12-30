import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/agent_catalog_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/node_backed/node_command_execution.dart';
import 'package:agent_orchestration/shared/data/node_backed/node_synchronized.dart';
import 'package:agent_orchestration/shared/data/repository/agent_catalog_repository.dart';
import 'package:flutter/foundation.dart';

final class NodeBackedAgentCatalogRepository extends ChangeNotifier
    implements AgentCatalogRepository, NodeSynchronized {
  NodeBackedAgentCatalogRepository({required NodeCommandChannel channel})
    : _channel = channel;

  final NodeCommandChannel _channel;
  AgentCatalog _catalog = AgentCatalog(offers: const <AgentOffer>[]);

  @override
  AgentCatalog get catalog => _catalog;

  @override
  Future<void> load() async {
    _catalog = await executeNodeCommand(_channel, const AgentCatalogCommand());
    notifyListeners();
  }

  @override
  Future<void> applyChange(node.ChangeTopic topic) async {}
}
