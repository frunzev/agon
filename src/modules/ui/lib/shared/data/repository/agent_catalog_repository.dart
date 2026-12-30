import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:flutter/foundation.dart';

abstract interface class AgentCatalogRepository implements Listenable {
  AgentCatalog get catalog;
}
