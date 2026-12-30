import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';

import '../../../support/fake_task_work_links.dart';
import '../../../support/fakes/fake_task_work.dart';
import '../../../support/random_inputs.dart';
import '../../../support/shell/other_device_runners.dart';

typedef RecordDeletionCase = ({
  List<AppRoute> routes,
  Future<void> Function() deleteRecord,
});

typedef _CaseBuilder = RecordDeletionCase Function(
  Random random,
  AppDependencies dependencies,
);

List<AppRoute> _withOptionalTop(
  Random random,
  List<AppRoute> stack,
  AppRoute top,
) {
  if (random.nextBool()) {
    return stack;
  }
  return <AppRoute>[...stack, top];
}

bool _hasOnlyStoppedRuns(AppDependencies dependencies, TaskId taskId) {
  final List<Run> runs = dependencies.taskRepository.listRuns(taskId);
  return runs.every((Run run) => !isRunActive(run));
}

RecordDeletionCase _buildSkillCase(
  Random random,
  AppDependencies dependencies,
) {
  final Skill skill = pickOne(
    random,
    dependencies.skillRepository.listSkills(),
  );
  return (
    routes: _withOptionalTop(random, <AppRoute>[
      const SectionRoute(AppSection.skills),
      SkillDetailRoute(skill.id),
    ], SkillDetailRoute(skill.id)),
    deleteRecord: () => dependencies.skillRepository.deleteSkill(skill.id),
  );
}

RecordDeletionCase _buildRuleCase(
  Random random,
  AppDependencies dependencies,
) {
  final Rule rule = pickOne(random, dependencies.ruleRepository.listRules());
  return (
    routes: _withOptionalTop(random, <AppRoute>[
      const SectionRoute(AppSection.rules),
      RuleDetailRoute(rule.id),
    ], RuleDetailRoute(rule.id)),
    deleteRecord: () => dependencies.ruleRepository.deleteRule(rule.id),
  );
}

RecordDeletionCase _buildJobCase(Random random, AppDependencies dependencies) {
  final List<Task> jobs = <Task>[
    for (final Task job in dependencies.jobRepository.listJobs())
      if (_hasOnlyStoppedRuns(dependencies, job.id)) job,
  ];
  final Task job = pickOne(random, jobs);
  return (
    routes: <AppRoute>[
      const SectionRoute(AppSection.jobs),
      JobDetailRoute(job.id),
    ],
    deleteRecord: () => dependencies.jobRepository.deleteJob(job.id),
  );
}

RecordDeletionCase _buildTaskCase(
  Random random,
  AppDependencies dependencies,
) {
  final List<Run> stoppedRuns = <Run>[
    for (final Task task in dependencies.taskRepository.listTasks())
      if (_hasOnlyStoppedRuns(dependencies, task.id))
        ...dependencies.taskRepository.listRuns(task.id),
  ];
  final Run run = pickOne(random, stoppedRuns);
  final List<AppRoute> runPages = _withOptionalTop(random, <AppRoute>[
    const SectionRoute(AppSection.tasks),
    TaskRunRoute(run.id),
  ], TaskRunRoute(run.id));
  final List<AppRoute> routes = random.nextBool()
      ? runPages
      : <AppRoute>[
          const SectionRoute(AppSection.tasks),
          TaskDetailRoute(run.taskId),
        ];
  return (
    routes: routes,
    deleteRecord: () => dependencies.taskRepository.deleteTask(run.taskId),
  );
}

RecordDeletionCase _buildWorkflowCase(
  Random random,
  AppDependencies dependencies,
) {
  final FakeTaskWork taskWork = buildTaskWorkOf(dependencies);
  final List<Workflow> unusedWorkflows = <Workflow>[
    for (final Workflow workflow
        in dependencies.workflowRepository.listWorkflows())
      if (!taskWork.isWorkflowInUse(workflow.id)) workflow,
  ];
  final WorkflowId workflowId = pickOne(random, unusedWorkflows).id;
  return (
    routes: _withOptionalTop(random, <AppRoute>[
      const SectionRoute(AppSection.workflows),
      WorkflowDetailRoute(workflowId),
    ], WorkflowChangeRoute(workflowId)),
    deleteRecord: () =>
        dependencies.workflowRepository.deleteWorkflow(workflowId),
  );
}

RecordDeletionCase _buildProjectCase(
  Random random,
  AppDependencies dependencies,
) {
  final FakeTaskWork taskWork = buildTaskWorkOf(dependencies);
  final WorkspaceId workspaceId = dependencies.workspaceRepository
      .currentWorkspace()
      .id;
  final List<Project> quietProjects = <Project>[
    for (final Project project in dependencies.projectRepository.listProjects(
      workspaceId,
    ))
      if (!taskWork.hasActiveRunInProjects(<ProjectId>{project.id})) project,
  ];
  final Project project = pickOne(random, quietProjects);
  final ProjectId projectId = project.id;
  final AppRoute top = random.nextBool()
      ? ProjectRequirementsRoute(projectId: projectId)
      : ProjectFilesRoute(
          projectId: projectId,
          repositoryAddress: project.repositories.first.address,
        );
  return (
    routes: _withOptionalTop(random, <AppRoute>[
      const SectionRoute(AppSection.projects),
      ProjectRoute(projectId),
    ], top),
    deleteRecord: () =>
        dependencies.projectRepository.deleteProject(projectId),
  );
}

RecordDeletionCase _buildRunnerCase(
  Random random,
  AppDependencies dependencies,
) {
  final List<Runner> otherRunners = listRunnersOnOtherDevices(dependencies);
  final DeviceId deviceId = pickOne(random, otherRunners).deviceId;
  final WorkspaceId workspaceId = dependencies.workspaceRepository
      .currentWorkspace()
      .id;
  return (
    routes: <AppRoute>[
      const SectionRoute(AppSection.devices),
      RunnerDetailRoute(deviceId),
    ],
    deleteRecord: () => dependencies.deviceRepository
        .removeDeviceFromWorkspace(deviceId, workspaceId),
  );
}

const List<_CaseBuilder> _caseBuilders = <_CaseBuilder>[
  _buildSkillCase,
  _buildRuleCase,
  _buildJobCase,
  _buildTaskCase,
  _buildWorkflowCase,
  _buildProjectCase,
  _buildRunnerCase,
];

RecordDeletionCase randomRecordDeletionCase(
  Random random,
  AppDependencies dependencies,
) {
  final _CaseBuilder buildCase = pickOne(random, _caseBuilders);
  return buildCase(random, dependencies);
}
