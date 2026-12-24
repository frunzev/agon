import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';

Listenable watchListedTasks(AppDependencies dependencies) {
  return Listenable.merge(<Listenable>[
    dependencies.taskRepository,
    dependencies.approvalRepository,
    dependencies.personStepRepository,
  ]);
}

List<ListedTask> readListedTasks(AppDependencies dependencies) {
  final TaskRepository taskRepository = dependencies.taskRepository;
  final List<ApprovalRequest> approvals = dependencies.approvalRepository
      .listApprovals();
  final List<OpenPersonStep> openSteps = dependencies.personStepRepository
      .listOpenPersonSteps();

  return <ListedTask>[
    for (final Task task in taskRepository.listTasks())
      describeListedTask(
        task: task,
        latestRun: taskRepository.listRuns(task.id).firstOrNull,
        approvals: approvals,
        openSteps: openSteps,
      ),
  ];
}
