import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';

import '../../../support/fake_task_work_links.dart';
import '../../node_backed/support/node_backed_harness.dart';
import '../../node_backed/support/simulated_catalog_node.dart';

const ProjectId _missingProjectId = ProjectId('project-missing');

typedef ProjectTwin = ({
  FakeProjectRepository fake,
  NodeBackedProjectRepository nodeBacked,
});

Future<ProjectTwin> loadProjectTwin(SimulatedCatalogNode simulated) async {
  final NodeBackedProjectRepository nodeBacked = NodeBackedProjectRepository(
    channel: simulated.channel,
    workspaceRepository: buildSingleWorkspaceRepository(),
  );
  await nodeBacked.load();
  final FakeProjectRepository fake = FakeProjectRepository(
    projects: nodeBacked.listProjects(harnessWorkspaceId),
    taskWork: buildEmptyTaskWork(),
  );
  return (fake: fake, nodeBacked: nodeBacked);
}

ProjectId pickListedProjectId(ProjectRepository repository, int at) {
  final List<Project> listed = repository.listProjects(harnessWorkspaceId);
  if (at >= listed.length) {
    return _missingProjectId;
  }
  return listed[at].id;
}
