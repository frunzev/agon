import 'package:agent_orchestration/features/projects/browse_files/file_content_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/conversation_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/task_file_panel.dart';
import 'package:agent_orchestration/shared/chat/suggestion_list.dart';
import 'package:agent_orchestration/shared/widgets/code_snippet.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/chat_composer_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';
import 'task_window_page_steps.dart';
import 'task_window_ui_world.dart';

const List<TaskWindowUiStep> taskWindowPressSteps = <TaskWindowUiStep>[
  TaskWindowUiStep(
    pattern: 'the user picks the command {string}',
    handler: _pickCommand,
  ),
  TaskWindowUiStep(
    pattern: 'the message box holds {string}',
    handler: _checkMessage,
  ),
  TaskWindowUiStep(
    pattern: 'the list of commands is closed',
    handler: _checkListClosed,
  ),
  TaskWindowUiStep(
    pattern: 'the user presses the name of the file {string}',
    handler: _pressFileName,
  ),
  TaskWindowUiStep(
    pattern: 'the file {string} shows beside the chat',
    handler: _checkFileBesideChat,
  ),
];

Future<void> _pickCommand(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) => pickCommand(world.tester, captures.texts.single);

Future<void> _checkMessage(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(readTypedMessage(world.tester), captures.texts.single);
}

Future<void> _checkListClosed(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.byType(SuggestionList), findsNothing);
}

Future<void> _pressFileName(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) => pressFileName(world.tester, captures.texts.single);

Future<void> _checkFileBesideChat(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async => expectFileBesideChat(world.tester, captures.texts.single);

Future<void> pickCommand(WidgetTester tester, String command) {
  final Finder listedCommand = find.descendant(
    of: find.byType(SuggestionList),
    matching: find.text(command),
  );
  return pressOn(tester, listedCommand);
}

String readTypedMessage(WidgetTester tester) {
  return readComposerInput(tester).controller.text.trim();
}

Future<void> pressFileName(WidgetTester tester, String path) {
  final Finder names = find.descendant(
    of: find.byType(CodeSnippet),
    matching: find.text(path),
  );
  return pressOn(tester, names.last);
}

void expectFileBesideChat(WidgetTester tester, String path) {
  final Rect chat = tester.getRect(find.byType(ConversationView));
  final Rect panel = tester.getRect(find.byType(TaskFilePanel));
  final FileContentView content = tester.widget(
    find.descendant(
      of: find.byType(TaskFilePanel),
      matching: find.byType(FileContentView),
    ),
  );

  expect(panel.left, greaterThanOrEqualTo(chat.right));
  expect(content.file.path, path);
}
