import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';

AgentPlace? choosePlace(List<AgentPlace> offers, AgentPlace wanted) {
  if (offers.contains(wanted)) {
    return wanted;
  }
  if (offers.contains(AgentPlace.container)) {
    return AgentPlace.container;
  }
  return null;
}

List<AgentPlace> listTaskPlaces(List<Runner> runners) {
  final bool canLeaveSandbox = runners.any(
    (Runner runner) => runner.offers.contains(AgentPlace.localProcess),
  );
  return canLeaveSandbox ? everyPlace : sandboxOnlyPlaces;
}

AgentPlace findShownPlace(List<AgentPlace> places, AgentPlace wanted) {
  return places.contains(wanted) ? wanted : defaultAgentPlace;
}

bool isPlaceOffered({
  required AgentPlace place,
  required List<Runner> runners,
}) {
  for (final Runner runner in runners) {
    if (runner.online && choosePlace(runner.offers, place) != null) {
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
