import 'package:agent_orchestration/features/tasks/run_task/changed_files_panel.dart';
import 'package:agent_orchestration/features/tasks/run_task/file_change_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_page_header.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/change_counts.dart';
import 'package:agent_orchestration/shared/widgets/code_snippet.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/line_patches.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'numbered_file_lines.dart';
import 'task_window_page_steps.dart';
import 'task_window_ui_world.dart';

const String _repositoryFolder = 'app';
const int _firstChangedLine = 3;
const int _secondChangedLine = 40;

String _describeNewLine(int number) => 'changed ${describeFileLine(number)}';

void _replaceLine(TaskWindowUiWorld world, String path, int number) {
  world.addFileDiff(
    FileDiff(
      path: '$_repositoryFolder/$path',
      kind: FileDiffKind.updated,
      patch: buildLinePatch(
        number: number,
        oldText: describeFileLine(number),
        newText: _describeNewLine(number),
      ),
    ),
  );
}

AppColors _readColors(TaskWindowUiWorld world) {
  return world.tester.element(find.byType(CodeSnippet)).colors;
}

void _expectChangedLine(
  TaskWindowUiWorld world, {
  required Color tint,
  required List<String> cells,
}) {
  final Finder row = find.descendant(
    of: find.byType(CodeSnippet),
    matching: find.byWidgetPredicate(
      (Widget widget) => widget is Container && widget.color == tint,
    ),
  );
  expect(row, findsOneWidget);

  final Iterable<Text> texts = world.tester.widgetList<Text>(
    find.descendant(of: row, matching: find.byType(Text)),
  );
  expect(<String>[
    for (final Text text in texts)
      (text.data ?? text.textSpan!.toPlainText()).trim(),
  ], cells);
}

Finder _findInPanel(Finder wanted) {
  return find.descendant(of: find.byType(ChangedFilesPanel), matching: wanted);
}

Future<void> _replaceLineOfFile(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  _replaceLine(world, captures.texts.last, captures.numbers.single);
}

Future<void> _checkOldText(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final int number = captures.numbers.single;
  _expectChangedLine(
    world,
    tint: _readColors(world).dangerTint,
    cells: <String>[
      '$number',
      captures.texts.single,
      describeFileLine(number),
    ],
  );
}

Future<void> _checkNewText(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final int number = captures.numbers.single;
  _expectChangedLine(
    world,
    tint: _readColors(world).addedTint,
    cells: <String>[
      '$number',
      captures.texts.single,
      _describeNewLine(number),
    ],
  );
}

Future<void> _changeTwoFiles(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String _, String firstPath, String secondPath] = captures.texts;
  _replaceLine(world, firstPath, _firstChangedLine);
  _replaceLine(world, secondPath, _firstChangedLine);
  _replaceLine(world, secondPath, _secondChangedLine);
}

Future<void> _keepWorking(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.stepStatus, StepStatus.running);
}

Future<void> _openChanges(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openTask(captures.texts.single);
  await world.tester.tap(find.byTooltip(changedFilesLabel));
  await pumpFrames(world.tester);
}

Future<void> _checkListedFiles(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String path in captures.texts) {
    expect(_findInPanel(find.text(path)), findsOneWidget);
  }

  final Iterable<ChangeCounts> shownCounts = world.tester
      .widgetList<ChangeCounts>(_findInPanel(find.byType(ChangeCounts)));
  expect(
    <(int, int)>[
      for (final ChangeCounts counts in shownCounts)
        (counts.addedCount, counts.removedCount),
    ],
    const <(int, int)>[(1, 1), (2, 2)],
  );
}

Future<void> _checkUnfoldedChanges(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.tap(_findInPanel(find.text(captures.texts.single)));
  await pumpFrames(world.tester);

  expect(_findInPanel(find.byType(FileChangeView)), findsNWidgets(2));
  for (final int number in const <int>[
    _firstChangedLine,
    _secondChangedLine,
  ]) {
    expect(
      _findInPanel(findCodeLine(_describeNewLine(number))),
      findsOneWidget,
    );
  }
}

const List<TaskWindowUiStep> taskWindowChangeSteps = <TaskWindowUiStep>[
  TaskWindowUiStep(
    pattern: 'the agent of {string} replaced line {int} of {string}',
    handler: _replaceLineOfFile,
  ),
  TaskWindowUiStep(
    pattern: 'line {int} shows the old text after {string} in red',
    handler: _checkOldText,
  ),
  TaskWindowUiStep(
    pattern: 'line {int} shows the new text after {string} in green',
    handler: _checkNewText,
  ),
  TaskWindowUiStep(
    pattern: 'the agent of {string} changed {string} and {string}',
    handler: _changeTwoFiles,
  ),
  TaskWindowUiStep(pattern: 'it is still working', handler: _keepWorking),
  TaskWindowUiStep(
    pattern: 'the user opens the changes of {string}',
    handler: _openChanges,
  ),
  TaskWindowUiStep(
    pattern: 'the app lists {string} and {string} with their counts',
    handler: _checkListedFiles,
  ),
  TaskWindowUiStep(
    pattern: 'opening {string} shows all its changes so far',
    handler: _checkUnfoldedChanges,
  ),
];
