import 'package:flutter_test/flutter_test.dart';

import '../shared/data/node_backed/support/run_writer.dart';
import '../support/node_run_window.dart';
import '../support/random_inputs.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'windows_ui_steps.dart';

const int _taskSeed = 1833202;

const List<WindowsUiStep> windowsTaskSteps = <WindowsUiStep>[
  WindowsUiStep(
    pattern: 'a task is open in a window of its own',
    handler: _openTaskWindow,
  ),
  WindowsUiStep(
    pattern: 'another device deletes the task',
    handler: _deleteTask,
  ),
  WindowsUiStep(
    pattern: 'the user opens another workspace in the first window',
    handler: _openAnotherWorkspace,
  ),
  WindowsUiStep(
    pattern: 'the window of the task says {string}',
    handler: _checkWords,
  ),
  WindowsUiStep(
    pattern:
        'the user sends it a picture and the message {string} while another '
        'workspace opens',
    handler: _sendWhileAnotherWorkspaceOpens,
  ),
  WindowsUiStep(
    pattern: 'both are locked with the key of the workspace of the task',
    handler: _checkWorkspaceKey,
  ),
];

Future<void> _openTaskWindow(
  WindowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.started = await openNodeRunWindow(
    world.tester,
    seededRandom(_taskSeed),
  );
}

Future<void> _deleteTask(
  WindowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  return deleteTaskOnAnotherDevice(world.tester, world.started);
}

Future<void> _openAnotherWorkspace(
  WindowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  return openWorkspaceInAnotherWindow(
    world.tester,
    world.started.rig,
    world.started.otherWorkspaceId,
  );
}

Future<void> _sendWhileAnotherWorkspaceOpens(
  WindowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.writer = RunWriter(
    started: world.started,
    text: captures.texts.single,
  );
  await world.tester.runAsync(world.writer.writeWhileAnotherWorkspaceOpens);
}

Future<void> _checkWorkspaceKey(
  WindowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String workspaceId = world.started.workspaceId.value;
  expect(world.writer.sealingWorkspaceIds, <String>[workspaceId, workspaceId]);
  await closeNodeRunWindow(world.tester, world.started.rig);
}

Future<void> _checkWords(
  WindowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.tester.takeException(), isNull);
  expect(find.text(captures.texts.single), findsOneWidget);
  await closeNodeRunWindow(world.tester, world.started.rig);
}
