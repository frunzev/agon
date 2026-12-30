import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

enum AgentStanding { added, notAdded, unknown }

AgentStanding findAgentStanding({
  required AgentSubscription subscription,
  required List<Runner> runners,
}) {
  final List<AgentLoginState> reportedStates = <AgentLoginState>[
    for (final Runner runner in runners)
      for (final RunnerAgent reported in runner.agents)
        if (reported.subscription == subscription) reported.state,
  ];

  if (reportedStates.contains(AgentLoginState.loggedIn)) {
    return AgentStanding.added;
  }
  final bool wasNeverAdded = reportedStates.isEmpty && !subscription.isFirst;
  if (wasNeverAdded) {
    return AgentStanding.notAdded;
  }
  if (reportedStates.isEmpty ||
      reportedStates.contains(AgentLoginState.unknown)) {
    return AgentStanding.unknown;
  }
  return AgentStanding.notAdded;
}
