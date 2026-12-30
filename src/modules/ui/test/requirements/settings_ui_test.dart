import 'dart:math';

import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/settings/support/settings_screen_harness.dart';
import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'computer_permission_ui_steps.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'settings_ui_steps.dart';
import 'settings_ui_world.dart';
import 'ui_scenarios.dart';

const int _mostChoices = 4;

void main() {
  for (final Scenario scenario in selectUiScenarios(settingsFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<SettingsUiWorld>(
        scenario: scenario,
        steps: <SettingsUiStep>[...settingsSteps, ...computerPermissionSteps],
        world: SettingsUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_change_approval_policy_property_changes_one_workspace', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1833101);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final SettingsUiWorld world = SettingsUiWorld(tester: tester);
      final List<Workspace> workspaces = await createRandomWorkspaces(
        random,
        world.app.dependencies,
      );
      final Map<String, ApprovalPolicy> expectedPolicies =
          <String, ApprovalPolicy>{
            for (final Workspace workspace in workspaces)
              workspace.name: workspace.approvalPolicy,
          };

      final int choiceCount = 1 + random.nextInt(_mostChoices);
      for (int count = 0; count < choiceCount; count += 1) {
        final String workspaceName = pickOne(random, workspaces).name;
        final ApprovalPolicy policy = pickOne(random, ApprovalPolicy.values);
        await choosePolicyInSettings(world, workspaceName, policy);
        expectedPolicies[workspaceName] = policy;
      }

      for (final MapEntry<String, ApprovalPolicy> expected
          in expectedPolicies.entries) {
        expect(
          world.findWorkspace(expected.key).approvalPolicy,
          expected.value,
          reason: expected.key,
        );
      }
    }
  });
}
