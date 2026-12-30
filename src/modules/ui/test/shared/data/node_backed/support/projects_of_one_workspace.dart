import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:flutter_test/flutter_test.dart';

final class ProjectsOfOneWorkspace extends Fake implements ProjectRepository {
  ProjectsOfOneWorkspace(this.workspaceId);

  final WorkspaceId workspaceId;

  @override
  Project findProject(ProjectId projectId) {
    return Project(
      id: projectId,
      workspaceId: workspaceId,
      name: 'website',
      repositories: const <Repository>[],
      approvalPolicy: null,
    );
  }
}
