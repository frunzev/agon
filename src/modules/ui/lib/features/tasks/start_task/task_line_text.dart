import 'package:agent_orchestration/features/tasks/approve_request/api.dart';
import 'package:agent_orchestration/features/tasks/shared/current_action_text.dart';
import 'package:agent_orchestration/features/tasks/shared/step_text.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/parts/status_labels.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';

const String _notStartedText = 'Not started';
const String _waitingForApprovalText = 'Waiting for your approval';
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
    TaskStatus.running => _describeWork(run, deviceNames),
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
  return describeFailureLine(failure);
}

String _describeWork(Run? run, DeviceNames deviceNames) {
  if (run == null) {
    return waitingForRunnerText;
  }

  final RunStep step = findCurrentStep(run);
  if (isWaitingForNextStep(run)) {
    return describeStepWait(step, deviceNames);
  }
  final String place = _describeRunnerPlace(step.runner, deviceNames);
  final String? action = describeCurrentAction(run: run, step: step);
  final String? progress = describeStepProgress(run);
  if (progress == null) {
    return '${action ?? _workingText}$place';
  }

  final String work = action == null
      ? step.name
      : lowercaseFirstLetter(action);
  return '${capitalizeFirstLetter(progress)}$place, $work';
}

String _describeRunnerPlace(DeviceId? runner, DeviceNames deviceNames) {
  if (runner == null) {
    return '';
  }
  return ' on ${deviceNames.describeDevice(runner)}';
}

String describeTaskAge(ListedTask listed, DateTime now) {
  if (listed.latestRun == null || listed.group == TaskGroup.toDo) {
    return '';
  }

  final DateTime moment = listed.latestMoment;
  if (countCalendarDaysBetween(moment, now) == 1) {
    return 'Yesterday';
  }
  final String since = describeTimeSince(moment, now);
  if (listed.group == TaskGroup.running && since.endsWith(_agoEnding)) {
    return since.substring(0, since.length - _agoEnding.length);
  }
  return since;
}
