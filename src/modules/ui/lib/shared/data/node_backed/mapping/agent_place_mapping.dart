import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/runner.dart';

List<PlaceOffer> mapPlaceOffersFromNode(List<node.PlaceOffer> offers) {
  return List<PlaceOffer>.unmodifiable(<PlaceOffer>[
    for (final node.PlaceOffer offer in offers)
      PlaceOffer(place: offer.place, problem: offer.problem),
  ]);
}
