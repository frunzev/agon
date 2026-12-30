import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import 'opened_node_library.dart';
import 'simulated_catalog_node.dart';

const String _homeWorkspaceName = 'home';

typedef HomeLibrary = ({
  SimulatedCatalogNode simulated,
  WorkspaceId workspaceId,
  OpenedLibrary opened,
});

Future<HomeLibrary> openHomeLibrary() async {
  final SimulatedCatalogNode simulated = SimulatedCatalogNode(
    hasAccount: true,
  );
  final WorkspaceId workspaceId = WorkspaceId(
    simulated.addWorkspace(_homeWorkspaceName)['id']! as String,
  );
  final OpenedLibrary opened = await openLibrary(simulated);
  return (simulated: simulated, workspaceId: workspaceId, opened: opened);
}
