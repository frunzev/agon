import 'package:agent_orchestration/shared/data/models/run.dart';

RunStep? findLatestStartedStep(Iterable<RunStep> steps) {
  RunStep? latestStep;
  DateTime? latestStart;
  for (final RunStep step in steps) {
    final DateTime? startedAt = step.startedAt;
    if (startedAt == null) {
      continue;
    }
    final DateTime? latestSoFar = latestStart;
    if (latestSoFar == null || !startedAt.isBefore(latestSoFar)) {
      latestStep = step;
      latestStart = startedAt;
    }
  }
  return latestStep;
}

RunStep chooseDefaultShownStep(Run run) {
  if (run.steps.isEmpty) {
    throw StateError('Run ${run.number} has no steps');
  }

  for (final RunStep step in run.steps) {
    if (step.status == StepStatus.running) {
      return step;
    }
  }
  return findLatestStartedStep(run.steps) ?? run.steps.first;
}

bool _isStepOfPerson(RunStep step) {
  final bool isAgentAtWork = step.status == StepStatus.running;
  return step.startedAt != null && step.runner == null && !isAgentAtWork;
}

RunStep findStepWithWork({required Run run, required RunStep shownStep}) {
  if (!_isStepOfPerson(shownStep)) {
    return shownStep;
  }

  final Iterable<RunStep> earlierSteps = run.steps.take(
    run.steps.indexOf(shownStep),
  );
  final Iterable<RunStep> earlierAgentSteps = earlierSteps.where(
    (RunStep step) => step.runner != null,
  );
  return findLatestStartedStep(earlierAgentSteps) ?? shownStep;
}

RunStep findShownStep({required Run run, required String? chosenStepName}) {
  for (final RunStep step in run.steps) {
    if (step.name == chosenStepName) {
      return step;
    }
  }
  return chooseDefaultShownStep(run);
}
