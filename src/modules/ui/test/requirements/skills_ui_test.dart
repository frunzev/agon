import 'dart:math';

import 'package:agent_orchestration/features/tasks/approve_request/approval_dialog.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/diff_line.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';
import 'random_runner_literals.dart';
import 'skills_decision_ui_steps.dart';
import 'skills_ui_steps.dart';
import 'skills_undo_ui_steps.dart';
import 'ui_scenarios.dart';

const int _mostLines = 8;
const String _changedSkill = 'ios-release';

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
        steps: <MainAgentUiStep>[
          ...skillsSteps,
          ...skillsUndoSteps,
          ...skillsDecisionSteps,
          ...listPageSteps<MainAgentUiWorld>(),
        ],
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

  testWidgets('test_decide_skill_change_property_saves_the_pressed_button', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2027201);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final MainAgentUiWorld world = MainAgentUiWorld(tester: tester);
      final ApprovalDecision decision = pickOne(
        random,
        ApprovalDecision.values,
      );
      proposeSkillChange(
        world,
        skillName: randomRunnerName(random),
        lines: _randomLines(random),
      );
      await openProposedChange(world);

      await pressOn(tester, findPressable(describeDecisionLabel(decision)));

      expectProposalDecided(world, decision);
      expect(find.byType(ApprovalDialog), findsNothing);
    }
  });

  testWidgets('test_undo_property_brings_any_earlier_instructions_back', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827501);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final MainAgentUiWorld world = MainAgentUiWorld(tester: tester);
      final String earlierInstructions = randomTaskTitle(random);
      rememberInstructions(world, _changedSkill, earlierInstructions);
      final Skill changedSkill = findNamedSkill(
        world.dependencies,
        _changedSkill,
      );
      await world.openApp(SkillDetailRoute(changedSkill.id));

      await pressOn(tester, findPressable('Undo'));

      final Skill restoredSkill = findNamedSkill(
        world.dependencies,
        _changedSkill,
      );
      expect(restoredSkill.instructions, earlierInstructions);
      expect(
        restoredSkill.history,
        hasLength(changedSkill.history.length - 1),
      );
    }
  });
}
