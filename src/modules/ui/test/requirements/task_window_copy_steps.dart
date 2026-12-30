import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/widgets/code_snippet.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/projects/browse_files/files_screen_pumps.dart';
import '../support/app_harness.dart';
import '../support/form_finders.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'task_window_page_steps.dart';
import 'task_window_ui_world.dart';

const List<TaskWindowUiStep> taskWindowCopySteps = <TaskWindowUiStep>[
  TaskWindowUiStep(
    pattern: 'the agent of {string} changed {string} to {string} in {string}',
    handler: _changeText,
  ),
  TaskWindowUiStep(
    pattern: 'the agent of {string} wrote the code {string} of {string}',
    handler: _writeCode,
  ),
  TaskWindowUiStep(
    pattern: 'the user copies the code of {string}',
    handler: _copyCode,
  ),
  TaskWindowUiStep(pattern: '{string} is copied', handler: _checkCopied),
];

Future<void> _changeText(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String _, String oldText, String newText, String path] =
      captures.texts;
  changeFile(world, path: path, oldText: oldText, newText: newText);
}

void changeFile(
  TaskWindowUiWorld world, {
  required String path,
  required String oldText,
  required String newText,
}) {
  world.addCall(
    'Edited $path',
    fileChanges: <FileChange>[
      FileChange(path: path, oldText: oldText, newText: newText),
    ],
  );
}

Future<void> _writeCode(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String _, String code, String path] = captures.texts;
  writeCodeInMessage(world, path: path, code: code);
}

void writeCodeInMessage(
  TaskWindowUiWorld world, {
  required String path,
  required String code,
}) {
  world.addLine('Said: This is the change:\n```$path\n$code\n```', null);
}

Future<void> _copyCode(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) => copyCodeOf(world, captures.texts.single);

Future<void> copyCodeOf(TaskWindowUiWorld world, String path) async {
  world.copiedTexts = recordClipboardTexts(world.tester);
  final Finder snippet = find.byWidgetPredicate(
    (Widget widget) => widget is CodeSnippet && widget.name == path,
  );
  await tapVisible(
    world.tester,
    find.descendant(of: snippet, matching: find.text('Copy')),
  );
  await pumpFrames(world.tester);
}

Future<void> _checkCopied(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.copiedTexts, captures.texts);
}
