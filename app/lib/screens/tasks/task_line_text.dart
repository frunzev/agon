import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/presentation/current_action_text.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/run_text.dart';
import 'package:agent_orchestration/presentation/time_phrases.dart';
import 'package:agent_orchestration/screens/approvals/approval_text.dart';

const String _notStartedText = 'Not started';
const String _waitingForApprovalText = 'Waiting for your approval';
const String _waitingForRunnerText = 'Waiting for a runner';
const String _workingText = 'Working';
const String _stoppedText = 'Stopped';
const String _finishedText = 'Finished';
const String _notPushedText = 'Finished, you denied the push';
const String _agoEnding = ' ago';

String describeTaskLine({
  required ListedTask listed,
  required List<Workflow> workflows,
  required DeviceNames deviceNames,
}) {
  final OpenPersonStep? question = listed.question;
  if (question != null) {
    return question.question;
  }
  final ApprovalRequest? approval = listed.approval;
  if (approval != null) {
    return _describeWaitingAction(listed.task, approval.action, workflows);
  }

  final Run? run = listed.latestRun;
  return switch (listed.task.status) {
    TaskStatus.toDo => run == null ? _notStartedText : _stoppedText,
    TaskStatus.waitingForApproval => _waitingForApprovalText,
    TaskStatus.failed => _describeFailure(run),
    TaskStatus.running => _describeWorkPlace(run, deviceNames),
    TaskStatus.done =>
      listed.keptBranches.isEmpty ? _finishedText : _notPushedText,
  };
}

String _describeWaitingAction(
  Task task,
  ApprovalAction action,
  List<Workflow> workflows,
) {
  if (action is PushCommitsAction) {
    return describePushWish(taskTitle: task.title, branch: action.branch);
  }
  return describeApprovalTitle(action, workflows);
}

String _describeFailure(Run? run) {
  final RunFailure? failure = run?.failure;
  if (failure == null) {
    return _stoppedText;
  }
  return 'Failed: ${lowercaseFirstLetter(failure.reason)}';
}

String _describeWorkPlace(Run? run, DeviceNames deviceNames) {
  final String work = _describeWork(run);
  final DeviceId? runner = run == null ? null : findCurrentStep(run).runner;
  if (runner == null) {
    return work;
  }
  return '$work on ${deviceNames.describeDevice(runner)}';
}

String _describeWork(Run? run) {
  if (run == null || run.status == RunStatus.queued) {
    return _waitingForRunnerText;
  }

  final RunStep step = findCurrentStep(run);
  final String? progress = describeStepProgress(run);
  if (progress != null) {
    return '${capitalizeFirstLetter(progress)}, ${step.name}';
  }
  return describeCurrentAction(run: run, step: step) ?? _workingText;
}

String describeTaskAge(ListedTask listed, DateTime now) {
  final Run? run = listed.latestRun;
  if (run == null || listed.group == TaskGroup.toDo) {
    return '';
  }

  final DateTime moment = run.finishedAt ?? run.startedAt;
  if (countCalendarDaysBetween(moment, now) == 1) {
    return 'Yesterday';
  }
  final String since = describeTimeSince(moment, now);
  if (listed.group == TaskGroup.running && since.endsWith(_agoEnding)) {
    return since.substring(0, since.length - _agoEnding.length);
  }
  return since;
}
