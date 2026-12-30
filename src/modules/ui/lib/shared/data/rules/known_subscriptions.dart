import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

List<AgentSubscription> listKnownSubscriptions(
  AgentKind agent,
  List<Runner> runners,
) {
  final Set<int> numbers = <int>{
    firstSubscriptionNumber,
    for (final Runner runner in runners)
      for (final RunnerAgent reported in runner.agents)
        if (reported.agent == agent) reported.subscriptionNumber,
  };
  final List<int> sortedNumbers = numbers.toList()..sort();
  return <AgentSubscription>[
    for (final int number in sortedNumbers) AgentSubscription(agent, number),
  ];
}

List<AgentSubscription> listAddedSubscriptions(
  AgentKind agent,
  List<Runner> runners,
) {
  return <AgentSubscription>[
    for (final AgentSubscription subscription in listKnownSubscriptions(
      agent,
      runners,
    ))
      if (runners.any((Runner runner) => runner.canRun(subscription)))
        subscription,
  ];
}

AgentSubscription findNextSubscription({
  required AgentKind agent,
  required List<AgentSubscription> taken,
}) {
  int number = firstSubscriptionNumber + 1;
  while (taken.contains(AgentSubscription(agent, number))) {
    number += 1;
  }
  return AgentSubscription(agent, number);
}
