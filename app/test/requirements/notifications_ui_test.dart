import 'package:flutter_test/flutter_test.dart';

import 'bound_features.dart';
import 'built_scenarios.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'notifications_ui_steps.dart';

void main() {
  for (final Scenario scenario in selectBuiltUiScenarios(
    notificationsFeatureFile,
  )) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<NotificationsUiWorld>(
        scenario: scenario,
        steps: listNotificationsSteps(),
        world: NotificationsUiWorld(tester: tester),
      );
    });
  }
}
