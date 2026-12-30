import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

List<AgentKind> listAgentsWithLogin(AgentPlace place) {
  return switch (place) {
    AgentPlace.localProcess => offeredAgents,
    AgentPlace.container => const <AgentKind>[AgentKind.claudeCode],
  };
}

List<AgentSubscription> listSubscriptionsWithLogin(
  AgentPlace place,
  List<RunnerAgent> extraLogins,
) {
  final List<AgentSubscription> subscriptions = <AgentSubscription>[];
  for (final AgentKind agent in listAgentsWithLogin(place)) {
    subscriptions.add(AgentSubscription(agent));

    for (final RunnerAgent extra in extraLogins) {
      if (extra.agent == agent && extra.place == place) {
        subscriptions.add(extra.subscription);
      }
    }
  }
  return subscriptions;
}

AgentPlace? findLoginPlace(
  AgentSubscription subscription,
  List<PlaceOffer> offers,
) {
  for (final PlaceOffer offer in offers) {
    final bool hasLoginThere = listAgentsWithLogin(offer.place)
        .contains(subscription.agent);
    final bool canBeKeptThere =
        subscription.isFirst || offer.place == AgentPlace.localProcess;
    if (hasLoginThere && canBeKeptThere) {
      return offer.place;
    }
  }
  return null;
}
