import 'package:agent_orchestration/features/tasks/run_task/tool_step_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/tool_text_block.dart';
import 'package:agent_orchestration/shared/chat/chat_message_views.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'numbered_file_lines.dart';
import 'task_window_page_steps.dart';
import 'task_window_ui_world.dart';

Finder _findAction(String sentence) {
  return find.descendant(
    of: find.byType(ToolStepView),
    matching: find.text(sentence),
  );
}

Future<void> _runCommand(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.addCall('Ran ${captures.texts.last}', input: captures.texts.last);
}

Future<void> _readFile(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.addCall('Read ${captures.texts.last}', input: captures.texts.last);
}

Future<void> _searchFolder(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String _, String searchedText, String folder] = captures.texts;
  world.addCall('Searched $folder for $searchedText', input: searchedText);
}

Future<void> _checkCurrentAction(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    find.descendant(
      of: find.byType(WorkingAgentView),
      matching: find.textContaining(captures.texts.single),
    ),
    findsOneWidget,
  );
}

Future<void> _startEditing(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.addCall('Edited ${captures.texts.single}');
  world.showLatestLog();
}

Future<void> _checkActionWithin(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.pump(Duration(seconds: captures.numbers.single));
  await _checkCurrentAction(world, captures, table);
}

Future<void> _checkLog(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String sentence = captures.texts.single;
  final int announcedCount = findAnnounced(sentence).evaluate().length;
  final int actionCount = _findAction(sentence).evaluate().length;
  expect(announcedCount + actionCount, 1, reason: sentence);
}

Future<void> _checkStillWorking(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.addLine('Started the agent', null);
  world.showLatestLog();
  await world.tester.pump();
  expect(find.byType(WorkingAgentView), findsOneWidget);
}

Future<void> _checkActionLine(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findAction(captures.texts.single), findsOneWidget);
}

Future<void> _runWithOutput(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _runCommand(world, captures, table);
  world.addOutput(writeNumberedLines(captures.numbers.single));
}

Future<void> _checkFoldedOutput(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _checkActionLine(world, captures, table);
  expect(find.byType(ToolTextBlock), findsNothing);
}

Future<void> _checkUnfolding(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.tap(find.byType(ToolStepView));
  await pumpFrames(world.tester);
  expect(find.byType(ToolTextBlock), findsOneWidget);
}

Future<void> _writeMessage(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.addLine('Said: ${captures.texts.last}', null);
}

Future<void> _runCommandBefore(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<LogLine> laterLines = List<LogLine>.of(world.log);
  world.log.clear();
  await _runCommand(world, captures, table);
  world.log.addAll(laterLines);
}

Future<void> _checkMessage(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String message = captures.texts.single;
  expect(
    find.descendant(
      of: find.byType(AgentMessageView),
      matching: findCodeLine(message),
    ),
    findsOneWidget,
  );
  expect(_findAction(message), findsNothing);
}

const List<TaskWindowUiStep> taskWindowLogSteps = <TaskWindowUiStep>[
  TaskWindowUiStep(
    pattern: 'the agent of {string} is running {string}',
    handler: _runCommand,
  ),
  TaskWindowUiStep(
    pattern: 'the task window shows {string} as the current action',
    handler: _checkCurrentAction,
  ),
  TaskWindowUiStep(
    pattern: 'its agent starts editing {string}',
    handler: _startEditing,
  ),
  TaskWindowUiStep(
    pattern: 'the task window shows {string} within {int} seconds',
    handler: _checkActionWithin,
  ),
  TaskWindowUiStep(pattern: 'the log shows {string}', handler: _checkLog),
  TaskWindowUiStep(
    pattern: 'its agent is still working',
    handler: _checkStillWorking,
  ),
  TaskWindowUiStep(
    pattern: 'the agent of {string} made the tool call Read {string}',
    handler: _readFile,
  ),
  TaskWindowUiStep(
    pattern: 'the agent of {string} made the tool call Bash {string}',
    handler: _runCommand,
  ),
  TaskWindowUiStep(
    pattern:
        'the agent of {string} made the tool call Grep {string} in {string}',
    handler: _searchFolder,
  ),
  TaskWindowUiStep(
    pattern: 'the log shows the line {string}',
    handler: _checkActionLine,
  ),
  TaskWindowUiStep(
    pattern: 'the agent of {string} ran {string} with {int} output lines',
    handler: _runWithOutput,
  ),
  TaskWindowUiStep(
    pattern: 'the log shows {string} with its output folded',
    handler: _checkFoldedOutput,
  ),
  TaskWindowUiStep(
    pattern: 'tapping the line unfolds the output',
    handler: _checkUnfolding,
  ),
  TaskWindowUiStep(
    pattern: 'the agent of {string} wrote {string}',
    handler: _writeMessage,
  ),
  TaskWindowUiStep(
    pattern: 'it ran {string} before',
    handler: _runCommandBefore,
  ),
  TaskWindowUiStep(
    pattern: '{string} shows as a message',
    handler: _checkMessage,
  ),
  TaskWindowUiStep(
    pattern: '{string} shows as an action line',
    handler: _checkActionLine,
  ),
];
