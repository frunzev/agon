import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';

bool isRouteRecordMissing({
  required AppRoute route,
  required AppDependencies dependencies,
}) {
  try {
    _lookUpRouteRecords(route: route, dependencies: dependencies);
  } on RecordNotFound {
    return true;
  }
  return false;
}

void _lookUpRouteRecords({
  required AppRoute route,
  required AppDependencies dependencies,
}) {
  switch (route) {
    case SkillDetailRoute(:final SkillId skillId):
      dependencies.skillRepository.findSkill(skillId);
    case RuleDetailRoute(:final RuleId ruleId):
      dependencies.ruleRepository.findRule(ruleId);
    case TaskDetailRoute(:final TaskId taskId):
      dependencies.taskRepository.findTask(taskId);
    case JobDetailRoute(:final TaskId jobId):
      dependencies.jobRepository.findJob(jobId);
    case TaskRunRoute(:final RunId runId):
      final Run run = dependencies.taskRepository.findRun(runId);
      dependencies.taskRepository.findTask(run.taskId);
    case WorkflowDetailRoute(:final WorkflowId workflowId) ||
        WorkflowChangeRoute(:final WorkflowId workflowId):
      dependencies.workflowRepository.findWorkflow(workflowId);
    case ProjectRoute(:final ProjectId projectId) ||
        ProjectFilesRoute(:final ProjectId projectId) ||
        ProjectRequirementsRoute(:final ProjectId projectId) ||
        ProjectRulesRoute(:final ProjectId projectId) ||
        RepositoryFileRoute(
          filesRoute: ProjectFilesRoute(:final ProjectId projectId),
        ):
      dependencies.projectRepository.findProject(projectId);
    case RunnerDetailRoute(:final DeviceId deviceId) ||
        RunnerTerminalRoute(runnerId: final DeviceId deviceId):
      dependencies.runnerRepository.findRunner(deviceId);
      dependencies.deviceRepository.findDevice(deviceId);
    case SectionRoute() ||
        AgonWorkRoute() ||
        WorkspaceSwitcherRoute() ||
        PairingCodeRoute() ||
        PairingApprovalRoute() ||
        SetupRoute():
      return;
  }
}
