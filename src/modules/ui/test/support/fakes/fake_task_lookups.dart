import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';

import '../fakes.dart';
import '../rules/workflow_problems.dart';

const String _taskKind = 'task';
const String _jobKind = 'job';
const int _invalidStatus = 400;
const int _conflictStatus = 409;

String describeTaskKind(Task task) {
  if (task.schedule == null) {
    return _taskKind;
  }
  return _jobKind;
}

Task findTaskIn(List<Task> tasks, TaskId taskId) {
  return findRecord(
    tasks,
    matches: (Task task) => task.id == taskId,
    kind: _taskKind,
    identifier: taskId.value,
  );
}

int findNextRunNumber(List<Run> runs, TaskId taskId) {
  int highestNumber = 0;

  for (final Run run in runs) {
    if (run.taskId == taskId && run.number > highestNumber) {
      highestNumber = run.number;
    }
  }

  return highestNumber + 1;
}

void refuseSecondActiveRun(Task task, List<Run> taskRuns) {
  if (taskRuns.any(isRunActive)) {
    throw AppServerRefusal(
      status: _conflictStatus,
      reason: 'the ${describeTaskKind(task)} is already running',
    );
  }
}

void refuseRetryingOlderRun(Task task, Run run, List<Run> taskRuns) {
  final int latestNumber = findNextRunNumber(taskRuns, task.id) - 1;
  if (run.number != latestNumber) {
    throw AppServerRefusal(
      status: _conflictStatus,
      reason:
          'only the latest run of the ${describeTaskKind(task)} can be '
          'retried',
    );
  }
}

Workflow? findStartableWorkflow(
  Task task,
  FakeWorkflowRepository workflowRepository,
) {
  final TaskDoer doer = task.doer;
  if (doer is! WorkflowDoer) {
    return null;
  }

  final Workflow workflow = workflowRepository.findWorkflowInAnyWorkspace(
    doer.workflowId,
  );
  final Workflow? signedVersion = workflowRepository.findSignedVersion(
    workflow.id,
  );
  if (signedVersion == null) {
    throw AppServerRefusal(
      status: _conflictStatus,
      reason: 'the workflow ${workflow.name} is not signed',
    );
  }

  final String? problem = describeWorkflowProblem(signedVersion);
  if (problem != null) {
    throw AppServerRefusal(status: _invalidStatus, reason: problem);
  }
  return signedVersion;
}
