import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/repository/agent_catalog_repository.dart';
import 'package:flutter/foundation.dart';

final class FakeAgentCatalogRepository extends ChangeNotifier
    implements AgentCatalogRepository {
  FakeAgentCatalogRepository({required this.catalog});

  @override
  final AgentCatalog catalog;
}
