import 'package:agent_orchestration/features/agents/talk_with_agon/agon_frame.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_row.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_settings.dart';
import 'package:agent_orchestration/shared/data/models/agon_placement.dart';
import 'package:agent_orchestration/shared/widgets/forms/form_field_block.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/widgets.dart';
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
      StepDefinition<TasksUiWorld>(
        pattern: 'the user opens the task {string}',
        handler: _openTask,
      ),
      StepDefinition<TasksUiWorld>(
        pattern: 'each choice under {string} has its own line',
        handler: _checkChoicesOnOwnLines,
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

Future<void> _openTask(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.openTask(captures.texts.single);

Future<void> _checkChoicesOnOwnLines(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder section = find.byWidgetPredicate(
    (Widget widget) =>
        widget is PageSection && widget.title == captures.texts.single,
  );
  final Finder settings = find.descendant(
    of: section,
    matching: find.byType(TaskSettings),
  );
  final Finder choices = find.descendant(
    of: settings,
    matching: find.byType(FormFieldBlock),
  );
  final double settingsWidth = world.tester.getSize(settings).width;

  expect(choices, findsWidgets);
  for (final Element choice in choices.evaluate()) {
    expect(choice.size!.width, settingsWidth);
  }
}
