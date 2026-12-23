import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/random_inputs.dart';
import '../support/workspace_device_finders.dart';
import 'support/devices_section_pumps.dart';

Finder _findAcmeDevice(String deviceName) {
  return findWorkspaceDevice(workspaceName: 'acme', deviceName: deviceName);
}

void main() {
  testWidgets('test_devices_screen_property_runner_rows_open_their_runner', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(12301);
    final AppDependencies dependencies = buildGalleryDependencies();
    final List<Runner> runners = dependencies.runnerRepository.listRunners();

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Runner runner = pickOne(random, runners);
      final AppNavigation navigation = await pumpDevicesSection(
        tester,
        size: pickOne(random, <Size>[phoneSize, desktopSize]),
        dependencies: dependencies,
      );
      final String name = dependencies.deviceRepository
          .findDevice(runner.deviceId)
          .name;
      await tapVisible(tester, _findAcmeDevice(name));
      await pumpFrames(tester);

      expect(navigation.currentRoute, RunnerDetailRoute(runner.deviceId));
    }
  });

  testWidgets('test_runner_detail_property_every_runner_renders', (
    WidgetTester tester,
  ) async {
    final AppDependencies dependencies = buildGalleryDependencies();

    for (final Runner runner in dependencies.runnerRepository.listRunners()) {
      await pumpApp(
        tester,
        size: phoneSize,
        route: RunnerDetailRoute(runner.deviceId),
        dependencies: dependencies,
      );

      final String name = dependencies.deviceRepository
          .findDevice(runner.deviceId)
          .name;
      expect(find.text(name), findsWidgets);
      expect(tester.takeException(), isNull);
    }
    expect(find.text('Offline · last seen 3 days ago'), findsOneWidget);
    expect(find.text('Nothing is running here.'), findsOneWidget);
  });
}
