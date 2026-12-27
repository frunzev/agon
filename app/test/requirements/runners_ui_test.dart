import 'dart:math';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/presentation/agent_place_text.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/runner_text.dart';
import 'package:agent_orchestration/screens/runners/runner_detail_screen.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../screens/devices/support/random_devices_page.dart';
import '../support/gallery/gallery_devices.dart';
import '../support/gallery/gallery_runners.dart';
import '../support/random_inputs.dart';
import '../support/runner_pages.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/literal_variation.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/tag_selection.dart';
import 'page_ui_steps.dart';
import 'random_runner_literals.dart';
import 'runner_page_ui_steps.dart';
import 'runner_server_ui_steps.dart';
import 'runners_ui_steps.dart';
import 'runners_ui_world.dart';

const String _listingScenario = 'The app lists every paired runner';
const String _runningTasksScenario =
    'The app shows every running task with its runner';
const String _newRunsLabelEnd = 'new runs';
const String _serverDownTitle = "Can't reach the app server";
const int _mostPresses = 4;
const String _deadRunnerScenario =
    'The app shows the dead runner and where work went on';

Future<void> _runRunnersUiScenario(WidgetTester tester, Scenario scenario) {
  return runScenario<RunnersUiWorld>(
    scenario: scenario,
    steps: <RunnersUiStep>[
      ...listRunnersUiSteps(),
      ...runnerPageSteps,
      ...runnerServerSteps,
      ...listPageSteps<RunnersUiWorld>(),
    ],
    world: RunnersUiWorld(tester: tester),
  );
}

Future<void> _runVariedScenarios(
  WidgetTester tester, {
  required String scenarioName,
  required Random random,
}) async {
  final Scenario scenario = findRunnersUiScenario(scenarioName);
  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final Scenario variedScenario = varyScenarioLiterals(
      scenario,
      randomRunnerLiteralReplacements(random),
    );
    await _runRunnersUiScenario(tester, variedScenario);
  }
}

void main() {
  final Feature feature = loadRequirementFeature(runnersFeatureFile);
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await _runRunnersUiScenario(tester, scenario);
    });
  }

  testWidgets('test_listing_paired_runners_property_lists_every_runner', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _listingScenario,
      random: seededRandom(140101),
    );
  });

  testWidgets('test_running_tasks_property_show_their_runner', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _runningTasksScenario,
      random: seededRandom(140102),
    );
  });

  testWidgets('test_dead_runner_property_shows_where_work_went_on', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _deadRunnerScenario,
      random: seededRandom(140103),
    );
  });

  testWidgets('test_lost_server_property_only_silent_runners_wait', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827103);
    final DeviceNames deviceNames = DeviceNames(galleryDevices);

    for (
      int runnerCount = 0;
      runnerCount <= galleryRunners.length;
      runnerCount += 1
    ) {
      final RunnersUiWorld world = RunnersUiWorld(tester: tester);
      final List<Runner> shuffledRunners = List<Runner>.of(galleryRunners)
        ..shuffle(random);
      final List<Runner> runners = shuffledRunners.sublist(0, runnerCount);
      final Set<DeviceId> answeringDevices = <DeviceId>{
        for (final Runner runner in runners)
          if (random.nextBool()) runner.deviceId,
      };
      answerOnlyFrom(world, answeringDevices);
      pairOnlyRunners(world, runners);
      await world.app.openApp(const SectionRoute(AppSection.devices));

      expect(find.text(_serverDownTitle), findsOneWidget);
      expect(
        find.textContaining(serverDownNotice),
        runners.isEmpty ? findsNothing : findsOneWidget,
      );
      for (final Runner runner in runners) {
        if (!runner.online) {
          continue;
        }
        final bool answers = answeringDevices.contains(runner.deviceId);
        final String busySlots =
            '${runner.slotsBusy} of ${runner.slotsTotal} busy';
        final String runnerName = deviceNames.describeDevice(runner.deviceId);
        final Finder row = findRunnerRow(world, runnerName);
        final Finder waitingNotice = find.textContaining(
          RegExp('Runs for .*$runnerName.* wait until the server is back'),
        );

        expect(
          findTextInRow(row, answers ? 'Online' : 'Unreachable'),
          findsOneWidget,
        );
        expect(
          findSlotsInRow(row, answers ? busySlots : 'Unknown'),
          findsOneWidget,
        );
        expect(waitingNotice, answers ? findsNothing : findsOneWidget);
      }
    }
  });

  testWidgets('test_pause_button_property_every_press_switches_new_runs', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827101);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunnersUiWorld world = RunnersUiWorld(tester: tester);
      final Runner runner = pickOne(random, galleryRunners);
      final int pressCount = 1 + random.nextInt(_mostPresses);
      await world.app.openApp(RunnerDetailRoute(runner.deviceId));

      for (int press = 0; press < pressCount; press += 1) {
        await pressOn(
          tester,
          find.descendant(
            of: find.byType(RunnerDetailScreen),
            matching: find.textContaining(_newRunsLabelEnd),
          ),
        );
      }

      final bool takesNewRuns = world.app.dependencies.runnerRepository
          .findRunner(runner.deviceId)
          .acceptingNewRuns;
      expect(takesNewRuns, pressCount.isEven);
    }
  });

  testWidgets('test_choose_offers_property_one_choice_always_stays', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827102);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunnersUiWorld world = RunnersUiWorld(tester: tester);
      final AgentPlace onlyPlace = pickOne(random, AgentPlace.values);
      offerPlaces(world, <AgentPlace>[onlyPlace]);
      await world.app.openApp(const RunnerDetailRoute(thisRunnerDeviceId));

      await clickPlace(world, describeAgentPlaceTitle(onlyPlace));
      expect(listOfferedPlaces(world), <String>[
        describeAgentPlaceTitle(onlyPlace),
      ]);

      for (final AgentPlace place in AgentPlace.values) {
        if (place != onlyPlace) {
          await clickPlace(world, describeAgentPlaceTitle(place));
        }
      }
      expect(listOfferedPlaces(world), hasLength(AgentPlace.values.length));
    }
  });
}
