import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/foundation.dart';

part 'setup_routes.dart';

@immutable
sealed class AppRoute {
  const AppRoute(this.section);

  final AppSection section;

  @override
  bool operator ==(Object other) {
    return other is AppRoute &&
        other.runtimeType == runtimeType &&
        other.identity == identity;
  }

  @override
  int get hashCode => Object.hash(runtimeType, identity);

  String get identity => section.name;

  LocalKey get pageKey => ValueKey<AppRoute>(this);
}

final class SectionRoute extends AppRoute {
  const SectionRoute(super.section);
}

final class TaskDetailRoute extends AppRoute {
  const TaskDetailRoute(this.taskId) : super(AppSection.tasks);

  final TaskId taskId;

  @override
  String get identity => taskId.value;
}

final class TaskRunRoute extends AppRoute {
  const TaskRunRoute(this.runId) : super(AppSection.tasks);

  final RunId runId;

  @override
  String get identity => runId.value;
}

final class JobDetailRoute extends AppRoute {
  const JobDetailRoute(this.jobId) : super(AppSection.jobs);

  final TaskId jobId;

  @override
  String get identity => jobId.value;
}

final class WorkflowChangeRoute extends AppRoute {
  const WorkflowChangeRoute(this.workflowId) : super(AppSection.workflows);

  final WorkflowId workflowId;

  @override
  String get identity => workflowId.value;
}

final class WorkspaceSwitcherRoute extends AppRoute {
  const WorkspaceSwitcherRoute() : super(AppSection.projects);
}

final class ProjectRoute extends AppRoute {
  const ProjectRoute(this.projectId) : super(AppSection.projects);

  final ProjectId projectId;

  @override
  String get identity => projectId.value;
}

final class ProjectFilesRoute extends AppRoute {
  const ProjectFilesRoute({
    required this.projectId,
    required this.repositoryAddress,
    this.branch,
    this.preferredRunnerId,
  }) : super(AppSection.projects);

  final ProjectId projectId;
  final String repositoryAddress;
  final String? branch;
  final DeviceId? preferredRunnerId;

  @override
  String get identity {
    final String branchText = branch ?? '';
    final String runnerText = preferredRunnerId?.value ?? '';
    return '${projectId.value} $repositoryAddress $branchText $runnerText';
  }
}

final class ProjectRequirementsRoute extends AppRoute {
  const ProjectRequirementsRoute({required this.projectId})
    : super(AppSection.projects);

  final ProjectId projectId;

  @override
  String get identity => projectId.value;
}

final class ProjectRulesRoute extends AppRoute {
  const ProjectRulesRoute(this.projectId) : super(AppSection.projects);

  final ProjectId projectId;

  @override
  String get identity => projectId.value;
}

final class RepositoryFileRoute extends AppRoute {
  const RepositoryFileRoute({
    required this.filesRoute,
    required this.source,
    required this.branch,
    required this.path,
    this.openFolders = const <String>[],
  }) : super(AppSection.projects);

  final ProjectFilesRoute filesRoute;
  final FilesFromRunner source;
  final String branch;
  final String path;
  final List<String> openFolders;

  RepositoryBranchLocation get location {
    return RepositoryBranchLocation(
      projectId: filesRoute.projectId,
      repositoryAddress: filesRoute.repositoryAddress,
      runnerId: source.runnerId,
      branch: branch,
    );
  }

  @override
  String get identity => '${filesRoute.identity} $branch $path';

  @override
  LocalKey get pageKey {
    return ValueKey<(ProjectFilesRoute, String)>((filesRoute, branch));
  }
}

final class WorkflowDetailRoute extends AppRoute {
  const WorkflowDetailRoute(this.workflowId) : super(AppSection.workflows);

  final WorkflowId workflowId;

  @override
  String get identity => workflowId.value;
}

final class SkillDetailRoute extends AppRoute {
  const SkillDetailRoute(this.skillId) : super(AppSection.skills);

  final SkillId skillId;

  @override
  String get identity => skillId.value;
}

final class RuleDetailRoute extends AppRoute {
  const RuleDetailRoute(this.ruleId)
    : listRoute = const SectionRoute(AppSection.rules),
      super(AppSection.rules);

  RuleDetailRoute.ofProject(this.ruleId, ProjectId projectId)
    : listRoute = ProjectRulesRoute(projectId),
      super(AppSection.projects);

  final RuleId ruleId;
  final AppRoute listRoute;

  @override
  String get identity => '${ruleId.value} ${listRoute.identity}';
}

final class AgonWorkRoute extends AppRoute {
  const AgonWorkRoute(super.section);
}

final class RunnerDetailRoute extends AppRoute {
  const RunnerDetailRoute(this.deviceId) : super(AppSection.devices);

  final DeviceId deviceId;

  @override
  String get identity => deviceId.value;
}

final class RunnerTerminalRoute extends AppRoute {
  const RunnerTerminalRoute(this.runnerId) : super(AppSection.devices);

  final DeviceId runnerId;

  @override
  String get identity => runnerId.value;
}

final class PairingCodeRoute extends AppRoute {
  const PairingCodeRoute() : super(AppSection.devices);
}

final class PairingApprovalRoute extends AppRoute {
  const PairingApprovalRoute() : super(AppSection.devices);
}
