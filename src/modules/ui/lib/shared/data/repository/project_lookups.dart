import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';

const String _projectKind = 'project';

mixin ProjectLookups {
  List<Project> get storedProjects;

  List<Project> listProjects(WorkspaceId workspaceId) {
    return List<Project>.unmodifiable(
      storedProjects.where(
        (Project project) => project.workspaceId == workspaceId,
      ),
    );
  }

  Project findProject(ProjectId projectId) {
    return findRecord(
      storedProjects,
      matches: (Project project) => project.id == projectId,
      kind: _projectKind,
      identifier: projectId.value,
    );
  }
}
