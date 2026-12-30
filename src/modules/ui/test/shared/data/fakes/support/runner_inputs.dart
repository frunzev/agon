import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

import '../../../../support/fakes.dart';
import '../../../../support/random_inputs.dart';
import '../../../../support/runner_memberships.dart';

const int _largestChoiceLength = 5;
const String _unknownDevicePrefix = 'unknown-device-';
const String _blockedPrefix = 'blocked ';

DeviceId randomUnknownDeviceId(Random random) {
  return DeviceId('$_unknownDevicePrefix${randomText(random)}');
}

String? randomOfferProblem(Random random) {
  if (random.nextBool()) {
    return null;
  }
  return '$_blockedPrefix${randomText(random)}';
}

List<PlaceOffer> randomPlaceOffers(Random random) {
  final List<PlaceOffer> offers = <PlaceOffer>[];

  for (final AgentPlace place in AgentPlace.values) {
    if (random.nextBool()) {
      offers.add(
        PlaceOffer(place: place, problem: randomOfferProblem(random)),
      );
    }
  }

  return offers;
}

List<AgentPlace> randomPlaceChoice(Random random) {
  final List<AgentPlace> choice = <AgentPlace>[
    pickOne(random, AgentPlace.values),
  ];
  final int extraCount = random.nextInt(_largestChoiceLength);

  for (int i = 0; i < extraCount; i += 1) {
    choice.add(pickOne(random, AgentPlace.values));
  }

  return choice;
}

FakeRunnerRepository buildRunnerRepository({
  required List<Runner> runners,
  required List<PlaceOffer>? offers,
  required String? problem,
}) {
  return buildMemberRunnerRepository(
    runners: runners,
    offers: offers,
    problem: problem,
  );
}

List<String> describeRunners(List<Runner> runners) {
  final List<String> descriptions = <String>[];

  for (final Runner runner in runners) {
    descriptions.add(describeRunner(runner));
  }

  return descriptions;
}

String describeRunner(Runner runner) {
  final List<String> fields = <String>[
    runner.deviceId.value,
    runner.labels.join(','),
    '${runner.slotsTotal}/${runner.slotsBusy}',
    runner.link.name,
    '${runner.online}',
    '${runner.acceptingNewRuns}',
    runner.offers.map((AgentPlace place) => place.name).join(','),
    runner.allowedHosts.join(','),
  ];
  return fields.join('|');
}
