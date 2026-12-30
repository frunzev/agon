import 'dart:math';

import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'agent_offers_probe.dart';

typedef TappedOffers = ({
  List<PlaceOffer> offers,
  OffersProbe probe,
  AgentPlace place,
});

Future<TappedOffers> tapRandomPlaceOfRandomOffers(
  WidgetTester tester,
  Random random,
) async {
  final List<PlaceOffer> offers = randomNodeOffers(random);
  final OffersProbe probe = await pumpOffersSection(tester, random, offers);
  final AgentPlace place = pickOne(random, AgentPlace.values);

  await tapOfferedPlace(tester, place);
  return (offers: offers, probe: probe, place: place);
}
