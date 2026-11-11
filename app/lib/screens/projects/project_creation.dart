import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';

final DraftedProject blankDraftedProject = DraftedProject(
  name: '',
  repositories: const <RepositoryDraft>[],
  agentAccess: AgentAccess.pushAfterApproval,
  approvalPolicy: null,
);

Future<Project> createProjectInCurrentWorkspace({
  required DraftedProject drafted,
  required ProjectRepository projectRepository,
  required WorkspaceRepository workspaceRepository,
}) {
  final ProjectDraft draft = drafted.toProjectDraft(
    workspaceRepository.currentWorkspace().id,
  );
  return projectRepository.createProject(draft);
}
