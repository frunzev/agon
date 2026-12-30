import 'package:flutter_test/flutter_test.dart';

import 'agon_on_the_desktop_chat_steps.dart';
import 'agon_on_the_desktop_control_steps.dart';
import 'agon_on_the_desktop_message_steps.dart';
import 'agon_on_the_desktop_screen_steps.dart';
import 'agon_on_the_desktop_ui_world.dart';
import 'agon_on_the_desktop_voice_steps.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'ui_scenarios.dart';

void main() {
  final List<Scenario> scenarios = selectUiScenarios(
    agonOnTheDesktopFeatureFile,
  );
  for (final Scenario scenario in scenarios) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<AgonOnTheDesktopWorld>(
        scenario: scenario,
        steps: <AgonOnTheDesktopStep>[
          ...listDesktopScreenSteps(),
          ...listDesktopControlSteps(),
          ...listDesktopChatSteps(),
          ...desktopMessageSteps,
          ...listDesktopVoiceSteps(),
        ],
        world: AgonOnTheDesktopWorld(tester: tester),
      );
    });
  }
}
