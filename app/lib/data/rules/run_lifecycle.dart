import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/rules/run_step_progress.dart';

const Set<StepStatus> _currentStepStatuses = <StepStatus>{
  StepStatus.running,
  StepStatus.waitingForApproval,
  StepStatus.waitingForPerson,
  StepStatus.failed,
};

bool isRunActive(Run run) => !isRunFinished(run.status);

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
    if (step.status != StepStatus.done) {
      return step;
    }
  }
  return run.steps.last;
}
