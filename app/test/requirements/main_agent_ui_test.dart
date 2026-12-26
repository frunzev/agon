import 'package:flutter_test/flutter_test.dart';

import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/tag_selection.dart';
import 'main_agent_answer_steps.dart';
import 'main_agent_image_steps.dart';
import 'main_agent_mention_steps.dart';
import 'main_agent_place_ui_steps.dart';
import 'main_agent_talk_ui_steps.dart';
import 'main_agent_ui_world.dart';
import 'main_agent_work_ui_steps.dart';

void main() {
  final Feature feature = loadRequirementFeature(mainAgentFeatureFile);
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<MainAgentUiWorld>(
        scenario: scenario,
        steps: <MainAgentUiStep>[
          ...listMainAgentTalkSteps(),
          ...listMainAgentAnswerSteps(),
          ...listMainAgentImageSteps(),
          ...listMainAgentMentionSteps(),
          ...listMainAgentPlaceSteps(),
          ...listMainAgentWorkSteps(),
        ],
        world: MainAgentUiWorld(tester: tester),
      );
    });
  }
}
