import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

List<Runner> listSubscriptionHolders(
  AgentSubscription subscription,
  List<Runner> runners,
) {
  return <Runner>[
    for (final Runner runner in runners)
      if (listSubscriptionPlaces(subscription, runner).isNotEmpty) runner,
  ];
}

List<AgentPlace> listSubscriptionPlaces(
  AgentSubscription subscription,
  Runner runner,
) {
  return <AgentPlace>[
    for (final RunnerAgent reported in runner.agents)
      if (reported.subscription == subscription &&
          (!subscription.isFirst || _mayBeLoggedIn(reported.state)))
        reported.place,
  ];
}

bool _mayBeLoggedIn(AgentLoginState state) {
  return state == AgentLoginState.loggedIn || state == AgentLoginState.unknown;
}
