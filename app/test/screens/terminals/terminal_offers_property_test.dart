import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/presentation/runner_text.dart';
import 'package:agent_orchestration/screens/terminals/choose_terminal_runner_dialog.dart';
import 'package:agent_orchestration/screens/terminals/new_terminal_button.dart';
import 'package:agent_orchestration/screens/terminals/runner_terminal_screen.dart';
import 'package:agent_orchestration/screens/terminals/terminal_offer.dart';
import 'package:agent_orchestration/screens/terminals/terminal_panel.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/fresh_app_pumps.dart';
import '../../support/random_inputs.dart';
import '../../support/sample_runners.dart';

const SectionRoute _devicesPage = SectionRoute(AppSection.devices);

List<Device> _listGalleryDevices() {
  return buildGalleryDependencies().deviceRepository.listDevices();
}

void main() {
  test('test_offers_terminal_property_only_clients_of_reached_runners', () {
    final Random random = seededRandom(66601);
    final List<Device> devices = _listGalleryDevices();

    for (final RunnerUnderServer sample in generateRunnersUnderServers(
      random,
    )) {
      final Device thisDevice = pickOne(random, devices);
      final bool isOffered = offersTerminal(
        runner: sample.runner,
        thisDevice: thisDevice,
        serverState: sample.serverState,
      );

      final RunnerReach reach = findRunnerReach(
        sample.runner,
        sample.serverState,
      );
      final bool isClient = thisDevice.role != DeviceRole.runner;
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
