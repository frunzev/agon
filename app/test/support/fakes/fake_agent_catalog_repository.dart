import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/repository/agent_catalog_repository.dart';

final class FakeAgentCatalogRepository extends ChangeNotifier
    implements AgentCatalogRepository {
  FakeAgentCatalogRepository({required this.catalog});

  @override
  final AgentCatalog catalog;
}
