import 'package:agent_orchestration/features/tasks/run_task/shown_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';

const Map<RunStatus, StepStatus> _wokenStepStatuses = <RunStatus, StepStatus>{
  RunStatus.failed: StepStatus.failed,
  RunStatus.cancelled: StepStatus.skipped,
  RunStatus.done: StepStatus.done,
};

typedef _RoundSpan = ({DateTime? startedAt, DateTime? finishedAt});

List<_RoundSpan> _listRoundSpans(RunStep step) {
  return <_RoundSpan>[
    (startedAt: step.startedAt, finishedAt: step.finishedAt),
    for (final EarlierRound round in step.earlierRounds)
      (startedAt: round.startedAt, finishedAt: round.finishedAt),
  ];
}

bool _spanCovers(_RoundSpan span, DateTime moment) {
  final DateTime? startedAt = span.startedAt;
  final DateTime? finishedAt = span.finishedAt;
  if (startedAt == null || moment.isBefore(startedAt)) {
    return false;
  }
  return finishedAt == null || !moment.isAfter(finishedAt);
}

bool _wasRunningAt(RunStep step, DateTime moment) {
  for (final _RoundSpan span in _listRoundSpans(step)) {
    if (_spanCovers(span, moment)) {
      return true;
    }
  }
  return false;
}

DateTime? _findFirstStartAfter(RunStep step, DateTime moment) {
  DateTime? firstStart;
  for (final _RoundSpan span in _listRoundSpans(step)) {
    final DateTime? startedAt = span.startedAt;
    if (startedAt == null || !startedAt.isAfter(moment)) {
      continue;
    }
    final DateTime? earliestSoFar = firstStart;
    if (earliestSoFar == null || startedAt.isBefore(earliestSoFar)) {
      firstStart = startedAt;
    }
  }
  return firstStart;
}

RunStep? _findNextStartedStep(List<RunStep> steps, DateTime moment) {
  RunStep? nextStep;
  DateTime? nextStart;
  for (final RunStep step in steps) {
    final DateTime? startedAt = _findFirstStartAfter(step, moment);
    if (startedAt == null) {
      continue;
    }
    final DateTime? earliestSoFar = nextStart;
    if (earliestSoFar == null || startedAt.isBefore(earliestSoFar)) {
      nextStep = step;
      nextStart = startedAt;
    }
  }
  return nextStep;
}

RunStep? _findWokenStep(Run run) {
  final StepStatus? wokenStatus = _wokenStepStatuses[run.status];
  return findLatestStartedStep(
    run.steps.where(
      (RunStep step) => step.runner != null && step.status == wokenStatus,
    ),
  );
}

bool _isAgentAtWork(RunStep step, DateTime moment) {
  return step.runner != null && _wasRunningAt(step, moment);
}

typedef MessageReader = ({RunStep step, String? name});

MessageReader findMessageReader({
  required Run run,
  required RunStep shownStep,
  required DateTime now,
}) {
  final RunStep step = _isAgentAtWork(shownStep, now)
      ? shownStep
      : findMessageStep(run: run, sentAt: now);
  final int agentsAtWork = run.steps
      .where((RunStep step) => _isAgentAtWork(step, now))
      .length;
  final bool needsName = agentsAtWork > 1 && _isAgentAtWork(step, now);
  return (step: step, name: needsName ? step.name : null);
}

RunStep findStepOfMessage({required Run run, required ChatMessage message}) {
  for (final RunStep step in run.steps) {
    if (step.name == message.forStep) {
      return step;
    }
  }
  return findMessageStep(run: run, sentAt: message.at);
}

RunStep findMessageStep({required Run run, required DateTime sentAt}) {
  if (run.steps.isEmpty) {
    throw StateError('Run ${run.number} has no steps');
  }

  for (final RunStep step in run.steps) {
    if (_wasRunningAt(step, sentAt)) {
      return step;
    }
  }
  return _findNextStartedStep(run.steps, sentAt) ??
      _findWokenStep(run) ??
      findCurrentStep(run);
}
