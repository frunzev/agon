import 'dart:math';

import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/screens/approvals/approval_dialog.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'approvals_ui_steps.dart';
import 'approvals_ui_world.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'random_runner_literals.dart';
import 'ui_scenarios.dart';

void main() {
  for (final Scenario scenario in selectUiScenarios(approvalsFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<ApprovalsUiWorld>(
        scenario: scenario,
        steps: approvalsSteps,
        world: ApprovalsUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_decide_property_one_tap_saves_the_tapped_decision', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1510101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ApprovalDecision decision = pickOne(
        random,
        ApprovalDecision.values,
      );
      final ApprovalsUiWorld world = ApprovalsUiWorld(tester: tester);
      world.askToPush(
        taskTitle: randomTaskTitle(random),
        branch: randomRunnerName(random),
      );
      await world.tasks.openTasks();

      await world.tapInTaskRow(describeDecisionLabel(decision));

      expect(world.askedApproval.decision?.decision, decision);
    }
  });
}
