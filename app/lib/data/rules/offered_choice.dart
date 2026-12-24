import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/agent_standing.dart';

AgentChoice fitChoiceToOffer(AgentChoice choice, AgentOffer offer) {
  final bool offersModel = offer.models.any(
    (AgentModel model) => model.identifier == choice.model,
  );
  final bool offersEffort = offer.efforts.any(
    (EffortLevel level) => level.effort == choice.effort,
  );

  return AgentChoice(
    agent: offer.agent,
    model: offersModel ? choice.model : offer.defaultModel,
    effort: offersEffort ? choice.effort : null,
  );
}

AgentChoice? findDefaultChoice({
  required AgentCatalog catalog,
  required List<Runner> runners,
}) {
  for (final AgentOffer offer in catalog.offers) {
    final AgentStanding standing = findAgentStanding(
      agent: offer.agent,
      runners: runners,
    );
    if (standing != AgentStanding.notAdded) {
      return AgentChoice(agent: offer.agent, model: offer.defaultModel);
    }
  }
  return null;
}
