import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/rules/kept_branches.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';

enum TaskGroup {
  needsYou('Needs you'),
  running('Running'),
  toDo('To do'),
  finished('Finished');

  TaskGroup(this.label);

  final String label;
}

final class ListedTask {
  const ListedTask({
    required this.task,
    required this.latestRun,
    required this.approval,
    required this.question,
    required this.keptBranches,
  });

  final Task task;
  final Run? latestRun;
  final ApprovalRequest? approval;
  final OpenPersonStep? question;
  final List<KeptBranch> keptBranches;

  TaskGroup get group {
    if (question != null || approval != null) {
      return TaskGroup.needsYou;
    }
    return switch (task.status) {
      TaskStatus.waitingForApproval || TaskStatus.failed => TaskGroup.needsYou,
      TaskStatus.running => TaskGroup.running,
      TaskStatus.toDo => TaskGroup.toDo,
      TaskStatus.done => TaskGroup.finished,
    };
  }
}

ApprovalRequest? _findPendingApproval(
  Run run,
  List<ApprovalRequest> approvals,
) {
  for (final ApprovalRequest approval in approvals) {
    if (approval.isPending && approval.runId == run.id) {
      return approval;
    }
  }
  return null;
}

OpenPersonStep? _findQuestion(Run run, List<OpenPersonStep> openSteps) {
  for (final OpenPersonStep openStep in openSteps) {
    if (openStep.runId == run.id) {
      return openStep;
    }
  }
  return null;
}

ListedTask describeListedTask({
  required Task task,
  required Run? latestRun,
  required List<ApprovalRequest> approvals,
  required List<OpenPersonStep> openSteps,
}) {
  if (latestRun == null) {
    return ListedTask(
      task: task,
      latestRun: null,
      approval: null,
      question: null,
      keptBranches: const <KeptBranch>[],
    );
  }

  final bool isActive = isRunActive(latestRun);
  return ListedTask(
    task: task,
    latestRun: latestRun,
    approval: isActive ? _findPendingApproval(latestRun, approvals) : null,
    question: isActive ? _findQuestion(latestRun, openSteps) : null,
    keptBranches: findKeptBranches(run: latestRun, approvals: approvals),
  );
}

List<ListedTask> keepTasksInGroup(List<ListedTask> tasks, TaskGroup group) {
  return <ListedTask>[
    for (final ListedTask listed in tasks)
      if (listed.group == group) listed,
  ];
}

const String _summarySeparator = ' · ';

String describeTaskGroups(List<ListedTask> tasks) {
  final int needingCount = keepTasksInGroup(tasks, TaskGroup.needsYou).length;
  final int runningCount = keepTasksInGroup(tasks, TaskGroup.running).length;
  final String needing = needingCount == 1
      ? '1 needs you'
      : '$needingCount need you';

  return <String>[
    if (needingCount > 0) needing,
    if (runningCount > 0) '$runningCount running',
  ].join(_summarySeparator);
}
