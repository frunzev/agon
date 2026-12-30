import 'dart:math';

import 'package:agent_orchestration/features/agents/choose_agent/check_choice_list_field.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'app_harness.dart';
import 'fakes.dart';
import 'gallery/gallery_devices.dart';
import 'gallery/gallery_identifiers.dart';
import 'runner_memberships.dart';

const DeviceId thisRunnerDeviceId = GalleryDeviceIds.airLaptop;

FakeDeviceRepository buildRunnerDevices({
  required String? peerAddressProblem,
}) {
  return FakeDeviceRepository(
    devices: galleryDevices,
    currentDeviceId: thisRunnerDeviceId,
    peerAddressProblem: peerAddressProblem,
    gitlessFolderPaths: const <String>{},
  );
}

FakeRunnerRepository buildOfferingRunners({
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

List<PlaceOffer> randomPlaceOffers(Random random) {
  final List<PlaceOffer> offers = <PlaceOffer>[
    for (final AgentPlace place in AgentPlace.values)
      if (random.nextBool())
        PlaceOffer(
          place: place,
          problem: place == AgentPlace.container && random.nextBool()
              ? 'Docker is not running ${random.nextInt(1000)}'
              : null,
        ),
  ];
  if (offers.isEmpty) {
    offers.add(
      const PlaceOffer(place: AgentPlace.localProcess, problem: null),
    );
  }
  return offers;
}

Set<AgentPlace> findOfferedPlaces(List<PlaceOffer> offers) {
  return <AgentPlace>{for (final PlaceOffer offer in offers) offer.place};
}

Set<AgentPlace>? findTickedPlaces(WidgetTester tester) {
  final Finder field = find.byType(CheckChoiceListField<AgentPlace>);
  if (field.evaluate().isEmpty) {
    return null;
  }
  return tester.widget<CheckChoiceListField<AgentPlace>>(field).selected;
}

Future<void> openRunnerPage(
  WidgetTester tester, {
  required DeviceId runnerId,
  required RunnerRepository runners,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: RunnerDetailRoute(runnerId),
    dependencies: replaceRepositories(
      buildGalleryDependencies(),
      deviceRepository: buildRunnerDevices(peerAddressProblem: null),
      runnerRepository: runners,
    ),
  );
}

Future<void> openDevicesWithRunners(
  WidgetTester tester, {
  required FakeRunnerRepository runners,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: const SectionRoute(AppSection.devices),
    dependencies: replaceRepositories(
      buildGalleryDependencies(),
      deviceRepository: buildRunnerDevices(peerAddressProblem: null),
      runnerRepository: runners,
    ),
  );
}
