import 'dart:math';

import 'package:agent_orchestration/features/devices/connect_devices/runner_notices.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import 'support/other_live_devices.dart';
import 'support/random_devices_checks.dart';
import 'support/random_devices_page.dart';

const String _serverDownTitle = "Can't reach the app server";
const String _pausedText = 'Paused';

void main() {
  testWidgets('test_devices_screen_build_property_follows_device_changes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(74201);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = await pumpRandomCompactDevicesPage(
        tester,
        random,
      );
      final Device? revoked = pickOtherLiveDevice(random, dependencies);
      if (revoked == null) {
        continue;
      }

      await dependencies.deviceRepository.revokeDevice(revoked.id);
      await pumpFrames(tester);

      expect(findSectionRow(allDevicesSectionTitle, revoked.id), findsNothing);
      expect(findSectionRow(workspaceSectionTitle, revoked.id), findsNothing);
    }
  });

  testWidgets('test_devices_screen_build_property_follows_server_changes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(74202);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = await pumpRandomDevicesPage(
        tester,
        random,
      );

      await dependencies.workspaceRepository.retryAppServer();
      await pumpFrames(tester);

      final List<Runner> runners = dependencies.runnerRepository.listRunners();
      final String? summary = describeRunnerSummary(
        runners: runners,
        server: dependencies.workspaceRepository.findAppServerStatus(),
      );
      expect(find.text(_serverDownTitle), findsNothing);
      if (summary != null) {
        expect(find.text(summary, findRichText: true), findsOneWidget);
      }
    }
  });

  testWidgets('test_devices_screen_build_property_follows_runner_changes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(74203);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = await pumpRandomCompactDevicesPage(
        tester,
        random,
      );
      final List<Runner> running = <Runner>[
        for (final Runner runner
            in dependencies.runnerRepository.listRunners())
          if (runner.acceptingNewRuns && runner.online) runner,
      ];
      if (running.isEmpty) {
        continue;
      }
      final Runner paused = pickOne(random, running);
      final Finder row = findSectionRow(
        workspaceSectionTitle,
        paused.deviceId,
      );
      expect(findTextInRow(row, _pausedText), findsNothing);

      await dependencies.runnerRepository.pauseRunner(paused.deviceId);
      await pumpFrames(tester);

      expect(findTextInRow(row, _pausedText), findsOneWidget);
    }
  });
}
