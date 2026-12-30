import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/data/rules/document_line_diff.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:agent_orchestration/shared/widgets/code_snippet.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'numbered_file_lines.dart';
import 'task_window_page_steps.dart';
import 'task_window_ui_world.dart';

FileChange _replaceLine({
  required String path,
  required int lineCount,
  required int number,
}) {
  final String oldText = writeNumberedLines(lineCount);
  final List<String> newLines = oldText.split('\n');
  newLines[number - 1] = 'changed ${describeFileLine(number)}';
  return FileChange(
    path: path,
    oldText: oldText,
    newText: newLines.join('\n'),
  );
}

Future<void> _addLines(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.lineCountByPath[captures.texts.last] = captures.numbers.single;
}

Future<void> _removeLines(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String path = captures.texts.single;
  final int addedCount = world.lineCountByPath[path]!;
  world.addCall(
    'Edited $path',
    fileChanges: <FileChange>[
      FileChange(
        path: path,
        oldText: 'kept\n${writeNumberedLines(captures.numbers.single)}',
        newText: 'kept\n${'added\n' * addedCount}'.trimRight(),
      ),
    ],
  );
}

Future<void> _saveFile(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.lineCountByPath[captures.texts.single] = captures.numbers.single;
}

Future<void> _replaceSavedLine(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final MapEntry<String, int> saved = world.lineCountByPath.entries.single;
  world.addCall(
    'Edited ${saved.key}',
    fileChanges: <FileChange>[
      _replaceLine(
        path: saved.key,
        lineCount: saved.value,
        number: captures.numbers.single,
      ),
    ],
  );
}

Future<void> _checkShownLines(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [int first, int last] = captures.numbers;
  for (int number = first; number <= last; number += 1) {
    expect(findCodeLine(describeFileLine(number)), findsOneWidget);
  }
  expect(findCodeLine(describeFileLine(first - 1)), findsNothing);
  expect(findCodeLine(describeFileLine(last + 1)), findsNothing);
}

Future<void> _checkNoOtherLine(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final CodeSnippet snippet = world.tester.widget(find.byType(CodeSnippet));
  final int unchangedCount = snippet.lines
      .where((SnippetLine line) => line.change == LineChange.unchanged)
      .length;
  expect(unchangedCount, 2 * shownLinesAroundChange);
}

Future<void> _createFile(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String path = captures.texts.last;
  world.addCall(
    'Wrote $path',
    fileChanges: <FileChange>[
      FileChange(
        path: path,
        oldText: '',
        newText: writeNumberedLines(captures.numbers.single),
      ),
    ],
  );
}

Future<void> _checkAddedLines(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final int count = captures.numbers.single;
  final Color green = world.tester
      .element(find.byType(CodeSnippet))
      .colors
      .addedTint;
  final Finder greenRows = find.byWidgetPredicate(
    (Widget widget) => widget is Container && widget.color == green,
  );
  expect(greenRows, findsNWidgets(count));
  expect(
    find.descendant(of: greenRows, matching: find.text(captures.texts.single)),
    findsNWidgets(count),
  );
}

Future<void> _deleteFile(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.addCall('Deleted ${captures.texts.last}');
}

Future<void> _changeLineNow(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final int number = captures.numbers.single;
  final String path = captures.texts.single;
  world.addCall(
    'Edited $path',
    fileChanges: <FileChange>[
      _replaceLine(path: path, lineCount: 2 * number, number: number),
    ],
  );
  world.showLatestLog();
}

Future<void> _checkDiffWithin(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [int number, int seconds] = captures.numbers;
  await world.tester.pump(Duration(seconds: seconds));
  expect(findCodeLine(describeFileLine(number)), findsOneWidget);
  expect(findCodeLine('changed ${describeFileLine(number)}'), findsOneWidget);
}

const List<TaskWindowUiStep> taskWindowDiffSteps = <TaskWindowUiStep>[
  TaskWindowUiStep(
    pattern: 'the agent of {string} added {int} lines to {string}',
    handler: _addLines,
  ),
  TaskWindowUiStep(
    pattern: 'it removed {int} line from {string}',
    handler: _removeLines,
  ),
  TaskWindowUiStep(pattern: '{string} has {int} lines', handler: _saveFile),
  TaskWindowUiStep(
    pattern: 'the agent of {string} replaced line {int}',
    handler: _replaceSavedLine,
  ),
  TaskWindowUiStep(
    pattern: 'the diff shows lines {int} to {int}',
    handler: _checkShownLines,
  ),
  TaskWindowUiStep(
    pattern: 'the diff shows no other line of {string}',
    handler: _checkNoOtherLine,
  ),
  TaskWindowUiStep(
    pattern: 'the agent of {string} created {string} with {int} lines',
    handler: _createFile,
  ),
  TaskWindowUiStep(
    pattern: 'all {int} lines show after {string} in green',
    handler: _checkAddedLines,
  ),
  TaskWindowUiStep(
    pattern: 'the agent of {string} deleted {string}',
    handler: _deleteFile,
  ),
  TaskWindowUiStep(
    pattern: 'the agent changes line {int} of {string}',
    handler: _changeLineNow,
  ),
  TaskWindowUiStep(
    pattern: 'the diff of line {int} shows within {int} seconds',
    handler: _checkDiffWithin,
  ),
];
