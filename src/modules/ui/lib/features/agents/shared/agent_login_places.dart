import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

List<AgentSubscription> listSubscriptionsWithLogin(
  AgentPlace place,
  List<RunnerAgent> extraLogins,
) {
  final List<AgentSubscription> subscriptions = <AgentSubscription>[];
  for (final AgentKind agent in offeredAgents) {
    subscriptions.add(AgentSubscription(agent));

    for (final RunnerAgent extra in extraLogins) {
      if (extra.agent == agent && extra.place == place) {
        subscriptions.add(extra.subscription);
      }
    }
  }
  return subscriptions;
}

AgentPlace? findLoginPlace(List<PlaceOffer> offers) {
  if (offers.isEmpty) {
    return null;
  }
  for (final PlaceOffer offer in offers) {
    if (offer.place == AgentPlace.container) {
      return offer.place;
    }
  }
  return offers.first.place;
}
