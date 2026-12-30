import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';

import 'identifier_ordered_records.dart';
import 'simulated_catalog_node.dart';
import 'simulated_node_replies.dart';
import 'unloaded_workspace_repositories.dart';

typedef OpenedProjects = ({
  NodeBackedWorkspaceRepository workspaces,
  NodeBackedProjectRepository projects,
});

typedef OpenedSiteProject = ({OpenedProjects opened, Project project});

Future<OpenedProjects> openProjects(SimulatedCatalogNode simulated) async {
  final NodeCommandChannel channel = buildSimulatedChannel(
    IdentifierOrderedCatalogNode(simulated).answer,
  );
  final NodeBackedWorkspaceRepository workspaces =
      buildUnloadedWorkspaceRepository(channel);
  final NodeBackedProjectRepository projects = NodeBackedProjectRepository(
    channel: channel,
    workspaceRepository: workspaces,
  );
  await workspaces.load();
  await projects.load();
  return (workspaces: workspaces, projects: projects);
}

Future<OpenedSiteProject> openSiteProject() async {
  final SimulatedCatalogNode simulated = SimulatedCatalogNode(
    hasAccount: true,
  );
  final WorkspaceId workspaceId = WorkspaceId(
    simulated.addWorkspace('home')['id']! as String,
  );
  final OpenedProjects opened = await openProjects(simulated);
  final Project project = await opened.projects.createProject(
    ProjectDraft(
      workspaceId: workspaceId,
      name: 'site',
      repositories: const <Repository>[],
      approvalPolicy: null,
    ),
  );
  return (opened: opened, project: project);
}

void closeProjects(OpenedProjects opened) {
  opened.projects.dispose();
  opened.workspaces.dispose();
}
