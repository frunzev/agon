import 'dart:convert';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_lookup.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_writing_device.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/sandboxed_agon.dart';
import 'package:agent_orchestration/features/projects/api.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/pairing_text.dart';

const String _shownPageOpening = '\n\n[Agon app] The user has this open: ';

String addShownPage({
  required String message,
  required AppRoute route,
  required AppDependencies dependencies,
}) {
  final JsonObject openPage = _describeShownPage(route, dependencies);
  final Object? shownPage = isAgonKeptAway(dependencies)
      ? hideComputerFacts(openPage)
      : openPage;
  return '$message$_shownPageOpening${jsonEncode(shownPage)}';
}

String readUserWords(String message) {
  final int pageStart = message.lastIndexOf(_shownPageOpening);
  if (pageStart < 0) {
    return message;
  }
  return message.substring(0, pageStart);
}

String describeShownPlace(AppRoute route, AppDependencies dependencies) {
  if (route is AgonWorkRoute) {
    return dependencies.agonStage.work?.name ?? route.section.label;
  }
  if (route is PairingApprovalRoute) {
    final PairingRequest? request = dependencies.pairingRepository
        .findPendingRequest();
    return request == null
        ? route.section.label
        : describePairingApproval(request.deviceName);
  }
  try {
    final String name =
        _findShownItem(route, dependencies)?.title ?? route.section.label;
    return switch (route) {
      ProjectFilesRoute() => 'Files',
      RepositoryFileRoute(:final String path) => fileNameOf(path),
      ProjectRequirementsRoute() => 'the requirements of $name',
      ProjectRulesRoute() => '$name rules',
      WorkflowDetailRoute() => 'the workflow $name',
      RunnerDetailRoute(:final DeviceId deviceId) =>
        dependencies.deviceRepository.findDevice(deviceId).name,
      RunnerTerminalRoute(:final DeviceId runnerId) =>
        'the terminal on '
            '${dependencies.deviceRepository.findDevice(runnerId).name}',
      PairingCodeRoute() => pairDeviceTitle,
      _ => name,
    };
  } on RecordNotFound {
    return route.section.label;
  }
}

JsonObject _describeShownPage(AppRoute route, AppDependencies dependencies) {
  final AgonItem? item = _findShownItem(route, dependencies);
  final Workspace workspace = dependencies.workspaceRepository
      .currentWorkspace();
  final DeviceId thisDevice = dependencies.deviceRepository.currentDevice().id;
  return <String, Object?>{
    ...describeWritingDevice(thisDevice),
    'workspace': <String, Object?>{
      'id': workspace.id.value,
      'name': workspace.name,
    },
    'section': route.section.label,
    if (item != null) 'item': encodeAgonItem(item),
    if (route is AgonWorkRoute) 'page': 'your draft',
    if (route is TaskRunRoute) 'run_id': route.runId.value,
    if (route is RunnerDetailRoute) 'device_id': route.deviceId.value,
    if (route is RunnerTerminalRoute) ...<String, Object?>{
      'page': 'terminal',
      'device_id': route.runnerId.value,
    },
    if (route is ProjectFilesRoute) 'repository': route.repositoryAddress,
    if (route is RepositoryFileRoute) ...<String, Object?>{
      'repository': route.filesRoute.repositoryAddress,
      'branch': route.branch,
      'file': route.path,
    },
    if (route is ProjectRequirementsRoute) ...<String, Object?>{
      'page': 'requirements',
      'guide': requirementsWorkGuide,
    },
    if (route is ProjectRulesRoute) 'page': 'rules',
  };
}

AgonItem? _findShownItem(AppRoute route, AppDependencies dependencies) {
  switch (route) {
    case TaskRunRoute(:final RunId runId):
      final Run run = dependencies.taskRepository.findRun(runId);
      return _findShownTask(run.taskId, dependencies);
    case TaskDetailRoute(:final TaskId taskId) ||
        JobDetailRoute(jobId: final TaskId taskId):
      return _findShownTask(taskId, dependencies);
    case ProjectRoute(:final ProjectId projectId) ||
        ProjectFilesRoute(:final ProjectId projectId) ||
        ProjectRequirementsRoute(:final ProjectId projectId) ||
        ProjectRulesRoute(:final ProjectId projectId) ||
        RepositoryFileRoute(
          filesRoute: ProjectFilesRoute(:final ProjectId projectId),
        ):
      return _findItem(AgonItemKind.project, projectId.value, dependencies);
    case WorkflowDetailRoute(:final WorkflowId workflowId) ||
        WorkflowChangeRoute(:final WorkflowId workflowId):
      return _findItem(AgonItemKind.workflow, workflowId.value, dependencies);
    case SkillDetailRoute(:final SkillId skillId):
      return _findItem(AgonItemKind.skill, skillId.value, dependencies);
    case RuleDetailRoute(:final RuleId ruleId):
      return _findItem(AgonItemKind.rule, ruleId.value, dependencies);
    case SectionRoute() ||
        AgonWorkRoute() ||
        WorkspaceSwitcherRoute() ||
        RunnerDetailRoute() ||
        RunnerTerminalRoute() ||
        PairingCodeRoute() ||
        PairingApprovalRoute() ||
        SetupRoute():
      return null;
  }
}

AgonItem _findShownTask(TaskId taskId, AppDependencies dependencies) {
  final Task task = dependencies.taskRepository.findTask(taskId);
  return AgonItem(
    kind: task.schedule == null ? AgonItemKind.task : AgonItemKind.job,
    id: task.id.value,
    title: task.title,
  );
}

AgonItem _findItem(
  AgonItemKind kind,
  String id,
  AppDependencies dependencies,
) {
  return findAgonItem(kind: kind, id: id, dependencies: dependencies);
}
