import 'package:flutter_test/flutter_test.dart';

import 'bound_features.dart';
import 'built_scenarios.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'hidden_files_ui_steps.dart';
import 'hidden_files_ui_world.dart';

void main() {
  for (final Scenario scenario in selectBuiltUiScenarios(
    hiddenFilesFeatureFile,
  )) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<HiddenFilesUiWorld>(
        scenario: scenario,
        steps: hiddenFilesSteps,
        world: HiddenFilesUiWorld(tester: tester),
      );
    });
  }
}
