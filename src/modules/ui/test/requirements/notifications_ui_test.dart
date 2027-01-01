import 'package:flutter_test/flutter_test.dart';

import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'notifications_ui_steps.dart';
import 'notifications_ui_world.dart';
import 'system_notifications_ui_steps.dart';
import 'two_clients_notification_ui_steps.dart';
import 'ui_scenarios.dart';

void main() {
  for (final Scenario scenario in selectUiScenarios(
    notificationsFeatureFile,
  )) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<NotificationsUiWorld>(
        scenario: scenario,
        steps: <NotificationsUiStep>[
          ...listNotificationsSteps(),
          ...systemNotificationsSteps,
          ...twoClientsNotificationSteps,
        ],
        world: NotificationsUiWorld(tester: tester),
      );
    });
  }
}
