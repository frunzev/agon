import 'dart:math';

import 'package:agent_orchestration/data/models/diff_line.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'main_agent_ui_world.dart';
import 'random_runner_literals.dart';
import 'skills_ui_steps.dart';
import 'ui_scenarios.dart';

const int _mostLines = 8;

List<DiffLine> _randomLines(Random random) {
  final int count = 1 + random.nextInt(_mostLines);
  return <DiffLine>[
    for (int index = 0; index < count; index += 1)
      DiffLine(
        change: pickOne(random, DiffLineChange.values),
        text: '$index ${randomTaskTitle(random)}',
      ),
  ];
}

void main() {
  for (final Scenario scenario in selectUiScenarios(skillsFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<MainAgentUiWorld>(
        scenario: scenario,
        steps: skillsSteps,
        world: MainAgentUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_approval_dialog_property_marks_every_changed_line', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1510401);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final MainAgentUiWorld world = MainAgentUiWorld(tester: tester);
      final List<DiffLine> lines = _randomLines(random);
      proposeSkillChange(
        world,
        skillName: randomRunnerName(random),
        lines: lines,
      );

      await openProposedChange(world);

      expectChangedLines(tester, lines);
    }
  });
}
