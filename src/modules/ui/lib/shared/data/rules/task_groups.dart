import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/asked_commands.dart';
import 'package:agent_orchestration/shared/data/rules/kept_branches.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';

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
    required this.approvals,
    required this.questions,
    required this.keptBranches,
  });

  final Task task;
  final Run? latestRun;
  final List<ApprovalRequest> approvals;
  final List<OpenPersonStep> questions;
  final List<KeptBranch> keptBranches;

  ApprovalRequest? get approval => approvals.firstOrNull;

  OpenPersonStep? get question => questions.firstOrNull;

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

  DateTime get latestMoment {
    return latestRun?.finishedAt ?? latestRun?.startedAt ?? task.createdAt;
  }
}

List<ApprovalRequest> listPendingApprovals(
  Run run,
  List<ApprovalRequest> approvals,
) {
  return <ApprovalRequest>[
    if (isRunActive(run))
      for (final ApprovalRequest approval in approvals)
        if (approval.isPending && approval.runId == run.id) approval,
  ];
}

List<OpenPersonStep> listQuestions(Run run, List<OpenPersonStep> openSteps) {
  return <OpenPersonStep>[
    if (isRunActive(run))
      for (final OpenPersonStep openStep in openSteps)
        if (openStep.runId == run.id) openStep,
  ];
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
      approvals: const <ApprovalRequest>[],
      questions: const <OpenPersonStep>[],
      keptBranches: const <KeptBranch>[],
    );
  }

  return ListedTask(
    task: task,
    latestRun: correctCommandLines(run: latestRun, approvals: approvals),
    approvals: listPendingApprovals(latestRun, approvals),
    questions: listQuestions(latestRun, openSteps),
    keptBranches: findKeptBranches(run: latestRun, approvals: approvals),
  );
}

List<ListedTask> keepTasksInGroup(List<ListedTask> tasks, TaskGroup group) {
  return <ListedTask>[
    for (final ListedTask listed in tasks)
      if (listed.group == group) listed,
  ];
}

List<ListedTask> orderNewestFirst(List<ListedTask> tasks) {
  return List<ListedTask>.of(tasks)..sort(
    (ListedTask first, ListedTask second) =>
        second.latestMoment.compareTo(first.latestMoment),
  );
}

List<ListedTask> orderTasksByGroup(List<ListedTask> tasks) {
  return <ListedTask>[
    for (final TaskGroup group in TaskGroup.values)
      ...keepTasksInGroup(tasks, group),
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
