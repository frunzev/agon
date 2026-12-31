import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/run_step_progress.dart';

const Set<StepStatus> _stepStatusesAtWork = <StepStatus>{
  StepStatus.running,
  StepStatus.waitingForApproval,
  StepStatus.waitingForPerson,
};

const Set<StepStatus> _currentStepStatuses = <StepStatus>{
  ..._stepStatusesAtWork,
  StepStatus.failed,
};

bool isRunActive(Run run) => !isRunFinished(run.status);

bool isWaitingForNextStep(Run run) {
  if (!isRunActive(run)) {
    return false;
  }
  return !run.steps.any(
    (RunStep step) => _stepStatusesAtWork.contains(step.status),
  );
}

bool isWaitingForRunner(Run run) {
  return isWaitingForNextStep(run) && findCurrentStep(run).runner == null;
}

RunStep findCurrentStep(Run run) {
  if (run.steps.isEmpty) {
    throw StateError('Run ${run.number} has no steps');
  }

  for (final RunStep step in run.steps) {
    if (_currentStepStatuses.contains(step.status)) {
      return step;
    }
  }

  if (run.status == RunStatus.done) {
    for (final RunStep step in run.steps.reversed) {
      if (step.status != StepStatus.skipped) {
        return step;
      }
    }
  }

  for (final RunStep step in run.steps) {
    if (step.status == StepStatus.waiting) {
      return step;
    }
  }

  for (final RunStep step in run.steps) {
    final bool endedWithTheRun = step.finishedAt == run.finishedAt;
    if (step.status == StepStatus.skipped && endedWithTheRun) {
      return step;
    }
  }
  return run.steps.last;
}
