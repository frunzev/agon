import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';

bool isPlaceOffered({
  required AgentPlace place,
  required List<Runner> runners,
}) {
  for (final Runner runner in runners) {
    if (runner.online && runner.offers.contains(place)) {
      return true;
    }
  }
  return false;
}

bool isWaitingForPlace({
  required Run run,
  required AgentPlace place,
  required List<Runner> runners,
}) {
  if (!_isWaitingForRunner(run)) {
    return false;
  }
  return !isPlaceOffered(place: place, runners: runners);
}

bool isWaitingForAnyRunner({required Run run, required List<Runner> runners}) {
  final bool isAnyOnline = runners.any((Runner runner) => runner.online);
  return !isAnyOnline && _isWaitingForRunner(run);
}

bool _isWaitingForRunner(Run run) {
  if (!isWaitingForNextStep(run)) {
    return false;
  }
  return run.steps.any(
    (RunStep step) => step.status == StepStatus.waiting && step.runner == null,
  );
}
