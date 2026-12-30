import 'dart:math';

import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'live_task_world.dart';
import 'random_runner_literals.dart';
import 'workflow_map_ui_steps.dart';
import 'workflow_round_ui_steps.dart';
import 'workflows_ui_world.dart';

const int _mostRounds = 4;
const int _mostPresses = 3;

void main() {
  testWidgets('test_press_round_property_every_press_opens_or_closes_it', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2036101);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WorkflowsUiWorld world = WorkflowsUiWorld(tester: tester);
      final String title = randomTaskTitle(random);
      final List<String> roundResults = randomDistinctTexts(
        random,
        count: 1 + random.nextInt(_mostRounds),
        generateText: randomRunnerName,
      );
      final int round = 1 + random.nextInt(roundResults.length);
      final int pressCount = 1 + random.nextInt(_mostPresses);
      finishRounds(
        world,
        title: title,
        stepName: 'write',
        roundResults: roundResults,
      );
      await world.app.openApp(TaskRunRoute(identifyLiveRun(title)));

      for (int press = 0; press < pressCount; press += 1) {
        await pressFold(tester, 'Round $round ');
      }

      final List<String> openedResults = <String>[
        if (pressCount.isOdd) roundResults[round - 1],
      ];
      for (final String roundResult in roundResults) {
        expect(
          find.text(roundResult),
          findsNWidgets(openedResults.contains(roundResult) ? 1 : 0),
        );
      }
    }
  });
}
