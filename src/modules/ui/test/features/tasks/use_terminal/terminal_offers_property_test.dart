import 'dart:math';

import 'package:agent_orchestration/features/tasks/use_terminal/choose_terminal_runner_dialog.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/new_terminal_button.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/runner_terminal_screen.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/terminal_offer.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/terminal_panel.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/rules/runner_reach.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/fresh_app_pumps.dart';
import '../../../support/random_inputs.dart';
import '../../../support/sample_runners.dart';

const SectionRoute _devicesPage = SectionRoute(AppSection.devices);

List<Device> _listGalleryDevices() {
  return buildGalleryDependencies().deviceRepository.listDevices();
}

void main() {
  test('test_offers_terminal_property_only_clients_of_online_runners', () {
    final Random random = seededRandom(66601);
    final List<Device> devices = _listGalleryDevices();

    for (final Runner runner in generateRunners(random)) {
      final Device thisDevice = pickOne(random, devices);
      final bool isOffered = offersTerminal(
        runner: runner,
        thisDevice: thisDevice,
      );

      final bool isClient = thisDevice.role != DeviceRole.runner;
      expect(isOffered, isClient && runner.online);
    }
  });

  test('test_offers_new_terminal_property_only_on_a_reachable_runner', () {
    final Random random = seededRandom(66604);
    final List<Device> devices = _listGalleryDevices();

    for (final Runner runner in generateRunners(random)) {
      final Device thisDevice = pickOne(random, devices);
      final AppServerStatus server = randomServerStatusFor(random, <Runner>[
        runner,
      ]);

      final bool isOffered = offersNewTerminal(
        runner: runner,
        server: server,
        thisDevice: thisDevice,
      );

      final bool isClient = thisDevice.role != DeviceRole.runner;
      final RunnerReach reach = findRunnerReach(
        runner: runner,
        server: server,
      );
      expect(isOffered, isClient && reach == RunnerReach.reachable);
    }
  });

  testWidgets('test_new_terminal_button_property_opens_on_the_chosen_runner', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(66602);
    final List<Device> devices = _listGalleryDevices();

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<Device> runners = devices.sublist(
        random.nextInt(devices.length),
      );
      final Device chosen = pickOne(random, runners);
      final AppNavigation navigation = AppNavigation(
        initialRoute: _devicesPage,
      );
      await pumpInFreshAppAtRandomWidth(
        tester,
        random: random,
        child: NewTerminalButton(runners: runners, navigation: navigation),
      );
      await tester.tap(find.text(newTerminalLabel));
      await pumpFrames(tester);
      final bool isAsked = runners.length > 1;
      expect(
        find.byType(ChooseTerminalRunnerDialog),
        isAsked ? findsOneWidget : findsNothing,
      );
      if (isAsked) {
        await tester.ensureVisible(find.text(chosen.name));
        await tester.tap(find.text(chosen.name));
        await pumpFrames(tester);
      }

      expect(navigation.currentRoute, RunnerTerminalRoute(chosen.id));
      navigation.dispose();
    }
  });

  testWidgets('test_runner_terminal_screen_property_closing_leads_back', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(66603);

    for (final Runner runner
        in buildGalleryDependencies().runnerRepository.listRunners()) {
      final RunnerTerminalRoute page = RunnerTerminalRoute(runner.deviceId);
      final AppNavigation navigation = await pumpApp(
        tester,
        size: random.nextBool() ? desktopSize : phoneSize,
        route: page,
        dependencies: buildGalleryDependencies(),
      );
      expect(find.byType(RunnerTerminalScreen), findsOneWidget);
      await tester.tap(find.bySemanticsLabel(closeTerminalLabel));
      await pumpFrames(tester);

      expect(navigation.currentRoute, RunnerDetailRoute(runner.deviceId));
      expect(find.byType(TerminalPanel), findsNothing);
    }
  });
}
