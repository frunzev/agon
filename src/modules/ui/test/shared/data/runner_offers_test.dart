import 'dart:math';

import 'package:agent_orchestration/features/agents/choose_agent/sandbox_section.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/fakes.dart';
import '../../support/form_finders.dart';
import '../../support/gallery/gallery_runners.dart';
import '../../support/random_inputs.dart';
import '../../support/runner_pages.dart';
import '../../support/sample_runners.dart';
import '../../support/sandbox_choices.dart';

void main() {
  testWidgets('test_runner_detail_property_this_device_shows_its_offers', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10112);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<PlaceOffer> offers = randomPlaceOffers(random);
      final bool isThisDevice = random.nextBool();
      final Runner otherRunner = galleryRunners.first;
      final DeviceId runnerId = isThisDevice
          ? thisRunnerDeviceId
          : otherRunner.deviceId;

      await openRunnerPage(
        tester,
        runnerId: runnerId,
        runners: buildOfferingRunners(
          runners: <Runner>[
            ...galleryRunners,
            buildOnlineRunnerOn(thisRunnerDeviceId),
          ],
          offers: offers,
          problem: null,
        ),
      );

      final bool? expectedSwitch = isThisDevice ? !isSandboxOff(offers) : null;
      expect(findSandboxSwitch(tester), expectedSwitch);
      final Matcher onThisDevice = isThisDevice
          ? findsOneWidget
          : findsNothing;
      final Matcher readOnly = isThisDevice ? findsNothing : findsOneWidget;
      expect(find.byType(SandboxSection), onThisDevice);
      expect(find.text(agentPlaceTitle), readOnly);
      if (!isThisDevice) {
        final String offersText = describeRunnerOffers(otherRunner.offers);
        expect(find.text(offersText), findsOneWidget);
      }
      final String? problem = findSandboxProblem(offers);
      if (problem != null) {
        expect(find.text(problem), onThisDevice);
      }
    }
  });

  testWidgets('test_runner_detail_property_the_switch_changes_the_offers', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10113);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<PlaceOffer> offers = randomPlaceOffers(random);
      final bool wasOn = !isSandboxOff(offers);
      final FakeRunnerRepository runners = buildOfferingRunners(
        runners: <Runner>[
          ...galleryRunners,
          buildOnlineRunnerOn(thisRunnerDeviceId),
        ],
        offers: offers,
        problem: null,
      );
      await openRunnerPage(
        tester,
        runnerId: thisRunnerDeviceId,
        runners: runners,
      );

      await tapSandboxSwitch(tester);
      if (wasOn) {
        await tapVisible(tester, find.text(turnSandboxOffLabel));
        await pumpFrames(tester);
      }

      expect(
        findOfferedPlaces(runners.findThisDeviceOffers()!),
        findSwitchedPlaces(isOn: !wasOn),
      );
      expect(findSandboxSwitch(tester), !wasOn);
    }
  });
}
