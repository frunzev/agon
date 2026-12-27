import 'package:agent_orchestration/data/models/run.dart';

RunStep? _findLatestStartedStep(Iterable<RunStep> steps) {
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
  return _findLatestStartedStep(run.steps) ?? run.steps.first;
}

RunStep findStepWithWork({required Run run, required RunStep shownStep}) {
  if (shownStep.status != StepStatus.waitingForPerson) {
    return shownStep;
  }

  final Iterable<RunStep> earlierSteps = run.steps.take(
    run.steps.indexOf(shownStep),
  );
  return _findLatestStartedStep(earlierSteps) ?? shownStep;
}

RunStep findShownStep({required Run run, required String? chosenStepName}) {
  for (final RunStep step in run.steps) {
    if (step.name == chosenStepName) {
      return step;
    }
  }
  return chooseDefaultShownStep(run);
}
