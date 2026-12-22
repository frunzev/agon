import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';

import 'workspace_world_inputs.dart';

List<ProjectId> listStoredWorldProjectIds(WorkspaceWorld world) {
  final List<ProjectId> projectIds = <ProjectId>[];
  for (final Project project in world.projects) {
    final List<Project> listed = world.projectRepository.listProjects(
      project.workspaceId,
    );
    if (listed.any((Project stored) => stored.id == project.id)) {
      projectIds.add(project.id);
    }
  }
  return projectIds;
}
