import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/runner.dart';

enum AgentStanding { added, notAdded, unknown }

AgentStanding findAgentStanding({
  required AgentKind agent,
  required List<Runner> runners,
}) {
  final List<AgentLoginState> reportedStates = <AgentLoginState>[
    for (final Runner runner in runners)
      for (final RunnerAgent reported in runner.agents)
        if (reported.agent == agent) reported.state,
  ];

  if (reportedStates.contains(AgentLoginState.loggedIn)) {
    return AgentStanding.added;
  }
  if (reportedStates.isEmpty ||
      reportedStates.contains(AgentLoginState.unknown)) {
    return AgentStanding.unknown;
  }
  return AgentStanding.notAdded;
}
