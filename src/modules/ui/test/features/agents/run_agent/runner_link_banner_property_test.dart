import 'dart:math';

import 'package:agent_orchestration/features/agents/run_agent/runner_link_banner.dart';
import 'package:agent_orchestration/features/agents/run_agent/runner_link_watch.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_devices.dart';
import '../../../support/random_inputs.dart';
import '../../../support/runner_pages.dart';
import '../../../support/screens/planned_refusal.dart';
import '../../../support/screens/refusing_work_repositories.dart';
import '../../../support/screens/runner_detail_harness.dart';

DeviceId _pickOtherRunner(Random random) {
  return pickOne(random, <DeviceId>[
    for (final DeviceId deviceId in runnerPageDeviceIds)
      if (deviceId != thisRunnerDeviceId) deviceId,
  ]);
}

String _nameDevice(DeviceId deviceId) {
  return galleryDevices.firstWhere((device) => device.id == deviceId).name;
}

Future<void> _waitForNextCheck(WidgetTester tester) async {
  await tester.pump(runnerLinkCheckInterval);
  await pumpFrames(tester);
}

void main() {
  testWidgets('test_runner_link_banner_property_only_for_a_lost_link', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1810501);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunnerDetailPage page = await openAnyRunnerPage(tester, random);
      page.runners.linksFoundNow[page.runnerId] = RunnerLink.unreachable;
      await _waitForNextCheck(tester);
      final bool isLost = !page.isThisDevice() && page.findRunner().online;

      expect(
        find.text(describeLostLink(_nameDevice(page.runnerId))),
        isLost ? findsOneWidget : findsNothing,
      );
      expect(
        find.text(describeLinkNeed(_nameDevice(page.runnerId))),
        isLost ? findsOneWidget : findsNothing,
      );
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_runner_link_banner_property_follows_every_check', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1810502);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunnerDetailPage page = await openRandomRunnerPage(
        tester,
        random,
        runnerId: _pickOtherRunner(random),
      );
      final bool isOnline = page.findRunner().online;

      for (int j = 0; j < 3; j += 1) {
        final RunnerLink link = pickOne(random, RunnerLink.values);
        page.runners.linksFoundNow[page.runnerId] = link;
        await _waitForNextCheck(tester);

        final bool isLost = isOnline && link == RunnerLink.unreachable;
        expect(
          find.byType(RunnerLinkBanner),
          isLost ? findsOneWidget : findsNothing,
        );
      }
    }
  });

  testWidgets('test_runner_link_banner_property_checks_only_what_can_fail', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1810503);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunnerDetailPage page = await openAnyRunnerPage(tester, random);
      final bool isChecked = !page.isThisDevice() && page.findRunner().online;
      await _waitForNextCheck(tester);

      expect(page.runners.linkCheckCount, isChecked ? greaterThan(1) : isZero);
    }
  });

  testWidgets('test_runner_link_banner_property_stops_with_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1810504);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunnerDetailPage page = await openRandomRunnerPage(
        tester,
        random,
        runnerId: _pickOtherRunner(random),
      );
      await tester.pumpWidget(const SizedBox.shrink());
      final int checksWhileOpen = page.runners.linkCheckCount;

      await _waitForNextCheck(tester);
      await _waitForNextCheck(tester);

      expect(page.runners.linkCheckCount, checksWhileOpen);
    }
  });

  testWidgets('test_runner_link_banner_property_a_refused_check_claims_'
      'nothing', (WidgetTester tester) async {
    final Random random = seededRandom(1810505);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DeviceId runnerId = _pickOtherRunner(random);
      final FakeRunnerRepository stored = buildOfferingRunners(
        runners: <Runner>[randomRunnerOn(random, runnerId)],
        offers: null,
        problem: null,
      );
      final PlannedRefusal refusal = PlannedRefusal()
        ..problem = randomExplainedRefusal(random).problem;

      await openRunnerPage(
        tester,
        runnerId: runnerId,
        runners: RefusingRunnerRepository(stored: stored, refusal: refusal),
      );
      expect(find.byType(RunnerLinkBanner), findsNothing);
      expect(tester.takeException(), isNull);

      final RunnerLink link = pickOne(random, RunnerLink.values);
      refusal.problem = null;
      stored.linksFoundNow[runnerId] = link;
      await _waitForNextCheck(tester);

      final bool isLost =
          stored.findRunner(runnerId).online && link == RunnerLink.unreachable;
      expect(
        find.byType(RunnerLinkBanner),
        isLost ? findsOneWidget : findsNothing,
      );
    }
  });
}
