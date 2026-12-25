import 'package:agent_orchestration/data/models/agon_placement.dart';
import 'package:agent_orchestration/screens/agon/agon_frame.dart';
import 'package:agent_orchestration/screens/tasks/task_row.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/shown_text_lines.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'tasks_ui_world.dart';

const List<StepDefinition<TasksUiWorld>> tasksBesideAgonSteps =
    <StepDefinition<TasksUiWorld>>[
      StepDefinition<TasksUiWorld>(
        pattern: 'the user keeps Agon to the right of the page',
        handler: _keepAgonAtRight,
      ),
      StepDefinition<TasksUiWorld>(
        pattern: 'the title {string} shows on one line',
        handler: _checkTitleOnOneLine,
      ),
    ];

Future<void> keepAgonAtRight(TasksUiWorld world) {
  return world.live.base.agonPlacementStore.savePlacement(AgonPlacement.panel);
}

int countTitleLines(TasksUiWorld world, String title) {
  final double panelLeft = world.tester.getRect(find.byType(AgonFrame)).left;
  final Finder row = find.byType(TaskRow);
  expect(world.tester.getRect(row).right, lessThanOrEqualTo(panelLeft));
  return countShownLines(
    world.tester,
    find.descendant(of: row, matching: find.text(title)),
  );
}

Future<void> _keepAgonAtRight(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) => keepAgonAtRight(world);

Future<void> _checkTitleOnOneLine(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(countTitleLines(world, captures.texts.single), 1);
}
