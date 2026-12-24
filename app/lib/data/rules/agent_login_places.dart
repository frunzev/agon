import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/runner.dart';

List<AgentKind> listAgentsWithLogin(AgentPlace place) {
  return switch (place) {
    AgentPlace.localProcess => AgentKind.values,
    AgentPlace.container => const <AgentKind>[AgentKind.claudeCode],
  };
}

AgentPlace? findLoginPlace(AgentKind agent, List<PlaceOffer> offers) {
  for (final PlaceOffer offer in offers) {
    if (listAgentsWithLogin(offer.place).contains(agent)) {
      return offer.place;
    }
  }
  return null;
}
