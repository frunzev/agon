import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';

Project? findTaskProject({
  required Task task,
  required ProjectRepository projectRepository,
}) {
  try {
    return projectRepository.findProject(task.projectId);
  } on RecordNotFound {
    return null;
  }
}

ProjectFilesRoute? findTaskFilesRoute({
  required Task task,
  required Run? run,
  required ProjectRepository projectRepository,
}) {
  final Project? project = findTaskProject(
    task: task,
    projectRepository: projectRepository,
  );
  if (project == null || project.repositories.isEmpty) {
    return null;
  }
  return ProjectFilesRoute(
    projectId: project.id,
    repositoryAddress: project.repositories.first.address,
    branch: run?.worktreeBranch,
    preferredRunnerId: run == null ? null : findCurrentStep(run).runner,
  );
}
