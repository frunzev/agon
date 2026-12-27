import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/agent_subscription.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/agent_standing.dart';
import 'package:agent_orchestration/data/rules/known_subscriptions.dart';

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
  for (final AgentOffer offer in catalog.offers) {
    final List<AgentSubscription> subscriptions = listKnownSubscriptions(
      offer.agent,
      runners,
    );
    for (final AgentSubscription subscription in subscriptions) {
      final AgentStanding standing = findAgentStanding(
        subscription: subscription,
        runners: runners,
      );
      if (standing != AgentStanding.notAdded) {
        return AgentChoice(
          agent: offer.agent,
          subscriptionNumber: subscription.number,
          model: offer.defaultModel,
        );
      }
    }
  }
  return null;
}
