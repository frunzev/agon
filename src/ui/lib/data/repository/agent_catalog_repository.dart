import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/models/agent_catalog.dart';

abstract interface class AgentCatalogRepository implements Listenable {
  AgentCatalog get catalog;
}
