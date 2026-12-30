import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:flutter/foundation.dart';

Listenable watchListedTasks(AppDependencies dependencies) {
  return Listenable.merge(<Listenable>[
    dependencies.taskRepository,
    dependencies.approvalRepository,
    dependencies.personStepRepository,
  ]);
}

List<ListedTask> readListedTasks(AppDependencies dependencies) {
  final List<ListedTask> tasks = _describeTasks(
    dependencies,
    dependencies.taskRepository.listTasks(),
  );
  return orderNewestFirst(tasks);
}

List<ListedTask> readListedTasksAndJobs(AppDependencies dependencies) {
  return _describeTasks(dependencies, <Task>[
    ...dependencies.taskRepository.listTasks(),
    ...dependencies.jobRepository.listJobs(),
  ]);
}

List<ListedTask> _describeTasks(
  AppDependencies dependencies,
  List<Task> tasks,
) {
  final TaskRepository taskRepository = dependencies.taskRepository;
  final List<ApprovalRequest> approvals = dependencies.approvalRepository
      .listApprovals();
  final List<OpenPersonStep> openSteps = dependencies.personStepRepository
      .listOpenPersonSteps();

  return <ListedTask>[
    for (final Task task in tasks)
      describeListedTask(
        task: task,
        latestRun: taskRepository.listRuns(task.id).firstOrNull,
        approvals: approvals,
        openSteps: openSteps,
      ),
  ];
}
