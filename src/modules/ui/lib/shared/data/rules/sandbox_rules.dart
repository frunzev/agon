import 'package:agent_orchestration/shared/data/models/runner.dart';

const List<AgentPlace> sandboxOnlyPlaces = <AgentPlace>[AgentPlace.container];
const List<AgentPlace> everyPlace = <AgentPlace>[
  AgentPlace.container,
  AgentPlace.localProcess,
];

bool isSandboxOff(List<PlaceOffer>? offers) {
  if (offers == null) {
    return false;
  }
  return offers.any(
    (PlaceOffer offer) => offer.place == AgentPlace.localProcess,
  );
}

String? findSandboxProblem(List<PlaceOffer> offers) {
  for (final PlaceOffer offer in offers) {
    if (offer.place == AgentPlace.container) {
      return offer.problem;
    }
  }
  return null;
}
