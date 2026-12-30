import 'dart:math';

import 'package:agent_orchestration/shared/chat/suggestion_list.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/chat_composer_harness.dart';
import '../support/line_patches.dart';
import '../support/random_inputs.dart';
import 'live_task_world.dart';
import 'page_ui_steps.dart';
import 'random_runner_literals.dart';
import 'task_window_end_ui_steps.dart';
import 'task_window_press_ui_steps.dart';
import 'task_window_reply_ui_steps.dart';
import 'task_window_ui_world.dart';

const int _mostCommands = 5;
const String _failedTask = 'Ship release 2.3';
const List<String> _storedFiles = <String>[
  'README.md',
  'package.json',
  'src/index.ts',
  'ios/Podfile',
];
const Map<ApprovalDecision, String> _commandButtons =
    <ApprovalDecision, String>{
      ApprovalDecision.approved: 'Approve command',
      ApprovalDecision.denied: 'Deny',
    };

void main() {
  testWidgets('test_pick_command_property_writes_only_the_picked_one', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2034101);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TaskWindowUiWorld world = TaskWindowUiWorld(tester: tester);
      world.slashCommands = randomDistinctTexts(
        random,
        count: 1 + random.nextInt(_mostCommands),
        generateText: randomRunnerName,
      );
      final String command = '/${pickOne(random, world.slashCommands)}';
      await world.openTask(randomTaskTitle(random));
      await tester.enterText(findComposerField(), '/');
      await pumpFrames(tester);

      await pickCommand(tester, command);

      expect(readTypedMessage(tester), command);
      expect(find.byType(SuggestionList), findsNothing);
    }
  });

  testWidgets('test_press_file_name_property_opens_the_pressed_file', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2034102);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TaskWindowUiWorld world = TaskWindowUiWorld(tester: tester);
      for (final String path in _storedFiles) {
        world.addFileDiff(
          FileDiff(
            path: 'app/$path',
            kind: FileDiffKind.updated,
            patch: buildLinePatch(
              number: 1 + random.nextInt(propertyIterations),
              oldText: 'old',
              newText: 'new',
            ),
          ),
        );
      }
      final String openedPath = pickOne(random, _storedFiles);
      await world.openTask(randomTaskTitle(random));

      await pressFileName(tester, openedPath);

      expectFileBesideChat(tester, openedPath);
    }
  });

  testWidgets('test_decide_command_property_saves_the_pressed_decision', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2034103);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TaskWindowUiWorld world = TaskWindowUiWorld(tester: tester);
      final String title = randomTaskTitle(random);
      final ApprovalDecision decision = pickOne(
        random,
        ApprovalDecision.values,
      );
      askToRun(world, title: title, command: randomRunnerName(random));
      await world.openTask(title);

      await pressOn(tester, findPressable(_commandButtons[decision]!));

      expectDecided(world, decision);
    }
  });

  testWidgets('test_answer_in_chat_property_sends_the_written_words', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2034104);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TaskWindowUiWorld world = TaskWindowUiWorld(tester: tester);
      final String title = randomTaskTitle(random);
      final String answer = randomTaskTitle(random);
      world.live.questions.ask(buildLiveQuestion(title));
      await world.openTask(title);

      await sendInComposer(tester, answer);

      expectAnswered(world, title: title, answer: answer);
      expect(readTypedMessage(tester), isEmpty);
    }
  });

  testWidgets('test_write_to_failed_run_property_shows_the_message', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2034105);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TaskWindowUiWorld world = TaskWindowUiWorld(tester: tester);
      final Run failedRun = findLatestRun(world, _failedTask);
      final String message = randomTaskTitle(random);
      await world.app.openApp(TaskRunRoute(failedRun.id));

      await sendInComposer(tester, message);

      expectSentMessage(tester, message);
      expect(findPressable('Retry'), findsOneWidget);
    }
  });
}
