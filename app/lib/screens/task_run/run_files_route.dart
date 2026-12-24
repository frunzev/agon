import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';
import 'package:agent_orchestration/presentation/run_text.dart';
import 'package:agent_orchestration/shell/app_route.dart';

ProjectFilesRoute? findRunFilesRoute({
  required Run run,
  required Task task,
  required ProjectRepository projectRepository,
}) {
  final Project project;
  try {
    project = projectRepository.findProject(task.projectId);
  } on RecordNotFound {
    return null;
  }
  if (project.repositories.isEmpty) {
    return null;
  }
  return ProjectFilesRoute(
    projectId: project.id,
    repositoryAddress: project.repositories.first.address,
    branch: run.worktreeBranch,
    preferredRunnerId: findCurrentStep(run).runner,
  );
}
