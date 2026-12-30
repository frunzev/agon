import 'dart:math';

import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/gallery/gallery_runs.dart';
import '../support/random_inputs.dart';
import '../support/screens/random_page_windows.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'page_ui_steps.dart';
import 'random_runner_literals.dart';
import 'task_window_change_steps.dart';
import 'task_window_copy_steps.dart';
import 'task_window_decision_steps.dart';
import 'task_window_diff_steps.dart';
import 'task_window_encryption_steps.dart';
import 'task_window_end_ui_steps.dart';
import 'task_window_file_steps.dart';
import 'task_window_handover_steps.dart';
import 'task_window_log_steps.dart';
import 'task_window_message_steps.dart';
import 'task_window_page_steps.dart';
import 'task_window_picture_steps.dart';
import 'task_window_press_ui_steps.dart';
import 'task_window_reply_ui_steps.dart';
import 'task_window_ui_world.dart';
import 'task_window_work_steps.dart';
import 'ui_scenarios.dart';

const int _mostPinPresses = 5;
const int _mostCodeLines = 5;

void main() {
  for (final Scenario scenario in selectUiScenarios(taskWindowFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<TaskWindowUiWorld>(
        scenario: scenario,
        steps: <TaskWindowUiStep>[
          ...taskWindowPageSteps,
          ...taskWindowLogSteps,
          ...taskWindowDiffSteps,
          ...taskWindowWorkSteps,
          ...taskWindowChangeSteps,
          ...taskWindowCopySteps,
          ...taskWindowFileSteps,
          ...taskWindowHandoverSteps,
          ...taskWindowPictureSteps,
          ...taskWindowMessageSteps,
          ...taskWindowDecisionSteps,
          ...taskWindowEndSteps,
          ...taskWindowEncryptionSteps,
          ...taskWindowPressSteps,
          ...taskWindowReplySteps,
        ],
        world: TaskWindowUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_task_page_property_no_task_mentions_encryption', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1823901);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TaskWindowUiWorld world = TaskWindowUiWorld(tester: tester);
      world.app.windowSize = randomPageWindowSize(random);

      await world.app.openApp(TaskRunRoute(pickOne(random, galleryRuns).id));

      expectNoEncryptionWord();
    }
  });

  testWidgets('test_keep_on_top_property_every_press_switches_the_window', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827801);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TaskWindowUiWorld world = TaskWindowUiWorld(tester: tester);
      final Run run = pickOne(random, galleryRuns);
      final int pressCount = 1 + random.nextInt(_mostPinPresses);
      await openOwnWindow(world, run.id);

      for (int press = 0; press < pressCount; press += 1) {
        final String label = press.isEven
            ? 'Keep on top'
            : 'Stop keeping on top';
        await pressOn(tester, findPressable(label));
      }

      expect(world.onTopSwitch.isKeptOnTop, pressCount.isOdd);
      expect(world.onTopSwitch.switchCount, pressCount);
    }
  });

  testWidgets('test_copy_property_gives_back_the_code_the_agent_wrote', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1833701);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TaskWindowUiWorld world = TaskWindowUiWorld(tester: tester);
      final String path = 'src/${randomRunnerName(random)}.rs';
      final List<String> codeLines = randomDistinctTexts(
        random,
        count: 1 + random.nextInt(_mostCodeLines),
        generateText: randomRunnerName,
      );
      final String code = codeLines.join('\n');
      if (random.nextBool()) {
        writeCodeInMessage(world, path: path, code: code);
      } else {
        changeFile(world, path: path, oldText: 'old', newText: code);
      }
      await world.openTask(randomTaskTitle(random));

      await copyCodeOf(world, path);

      expect(world.copiedTexts, <String>[code]);
    }
  });
}
