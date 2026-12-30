import 'dart:math';

import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/hosted_windows.dart';
import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'ui_scenarios.dart';
import 'windows_task_ui_steps.dart';
import 'windows_ui_steps.dart';

const int _windowCount = 2;
const int _mostMoves = 5;

void main() {
  for (final Scenario scenario in selectUiScenarios(windowsFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<WindowsUiWorld>(
        scenario: scenario,
        steps: const <WindowsUiStep>[...windowsSteps, ...windowsTaskSteps],
        world: WindowsUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_answer_window_menu_property_windows_move_on_their_own', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1833201);
    final List<AppSection> railSections = <AppSection>[
      for (final RailGroup group in railGroups) ...group.sections,
    ];
    final WindowsUiWorld world = WindowsUiWorld(tester: tester);
    world.hosted = await pumpHostedWindows(tester);
    await chooseNewWindow(world);
    final List<String> expectedSections = readWindowSections(world);

    final int moveCount = 1 + random.nextInt(_mostMoves);
    for (int move = 0; move < moveCount; move += 1) {
      final int windowIndex = random.nextInt(_windowCount);
      final String sectionLabel = pickOne(random, railSections).label;
      await openSectionInWindow(
        world,
        windowIndex: windowIndex,
        sectionLabel: sectionLabel,
      );
      expectedSections[windowIndex] = sectionLabel;

      expect(readWindowSections(world), expectedSections);
    }
  });
}
