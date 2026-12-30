import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import 'simulated_catalog_node.dart';

typedef SimulatedWorkspaceNode = ({
  SimulatedCatalogNode node,
  List<WorkspaceId> workspaceIds,
});

SimulatedWorkspaceNode buildSimulatedWorkspaceNode(
  List<String> workspaceNames,
) {
  final SimulatedCatalogNode simulated = SimulatedCatalogNode(
    hasAccount: true,
  );
  final List<WorkspaceId> workspaceIds = <WorkspaceId>[
    for (final String name in workspaceNames)
      WorkspaceId(simulated.addWorkspace(name)['id']! as String),
  ];
  return (node: simulated, workspaceIds: workspaceIds);
}
