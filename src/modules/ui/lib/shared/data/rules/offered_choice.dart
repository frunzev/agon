import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/agent_standing.dart';
import 'package:agent_orchestration/shared/data/rules/known_subscriptions.dart';

AgentChoice fitChoiceToOffer(AgentChoice choice, AgentOffer offer) {
  final bool offersModel = offer.models.any(
    (AgentModel model) => model.identifier == choice.model,
  );
  final bool offersEffort = offer.efforts.any(
    (EffortLevel level) => level.effort == choice.effort,
  );

  return AgentChoice(
    agent: offer.agent,
    subscriptionNumber: choice.subscriptionNumber,
    model: offersModel ? choice.model : offer.defaultModel,
    effort: offersEffort ? choice.effort : null,
  );
}

AgentChoice? findDefaultChoice({
  required AgentCatalog catalog,
  required List<Runner> runners,
}) {
  for (final AgentStanding wanted in const <AgentStanding>[
    AgentStanding.added,
    AgentStanding.unknown,
  ]) {
    for (final AgentOffer offer in catalog.offers) {
      for (final AgentSubscription subscription in listKnownSubscriptions(
        offer.agent,
        runners,
      )) {
        final AgentStanding standing = findAgentStanding(
          subscription: subscription,
          runners: runners,
        );
        if (standing == wanted) {
          return AgentChoice(
            agent: offer.agent,
            subscriptionNumber: subscription.number,
            model: offer.defaultModel,
          );
        }
      }
    }
  }
  return null;
}
