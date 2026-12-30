import 'package:agent_orchestration/features/main_window/menu/rail_link.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_row.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_option_tile.dart';
import 'package:flutter/material.dart' hide DataTable;
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/hovered_cursor.dart';
import '../support/message_box_menus.dart';
import '../support/painted_fills.dart';
import 'agent_choice_steps.dart';
import 'appearance_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';

const SectionRoute _tasksPage = SectionRoute(AppSection.tasks);

const List<AppearanceUiStep> appearancePointerSteps = <AppearanceUiStep>[
  AppearanceUiStep(
    pattern: 'the app is shown in the light appearance',
    handler: _showLightApp,
  ),
  AppearanceUiStep(
    pattern: 'the app is shown in the dark appearance',
    handler: _showDarkApp,
  ),
  AppearanceUiStep(
    pattern: 'the user moves the pointer over a side menu entry',
    handler: _pointAtSideMenu,
  ),
  AppearanceUiStep(
    pattern: 'the user moves the pointer over an entry of a dropdown',
    handler: _pointAtDropdown,
  ),
  AppearanceUiStep(
    pattern: 'the user moves the pointer over a task',
    handler: _pointAtTask,
  ),
  AppearanceUiStep(
    pattern: 'its background differs from the one around it',
    handler: _checkMarked,
  ),
  AppearanceUiStep(
    pattern: '{string} is selected in the side menu',
    handler: _checkSelected,
  ),
  AppearanceUiStep(
    pattern: 'the user moves the pointer over {string}',
    handler: _pointAtNamedEntry,
  ),
  AppearanceUiStep(
    pattern: '{string} keeps its selected color',
    handler: _checkSelectedColor,
  ),
];

Finder _findRailLink(String label) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is RailLink && widget.section.label == label,
  );
}

Finder _findRailText(String label) {
  return find.descendant(of: _findRailLink(label), matching: find.text(label));
}

Future<void> _pointAt(AppearanceUiWorld world, Finder shownText) async {
  final WidgetTester tester = world.tester;
  final Color pointedFill = tester.element(shownText).colors.pointedFill;
  final TestGesture mouse = await hoverMouseAt(tester, Offset.zero);
  addTearDown(mouse.removePointer);
  await pumpFrames(tester);
  world.pointedFillsBefore = countPaintedFills(
    findInkLayer(tester, shownText),
    pointedFill,
  );

  await mouse.moveTo(tester.getCenter(shownText));
  await pumpFrames(tester);
  world.pointedFillsAfter = countPaintedFills(
    findInkLayer(tester, shownText),
    pointedFill,
  );
}

Future<void> _showLightApp(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.rememberAppearance(Appearance.light);
  await world.openApp(_tasksPage);
}

Future<void> _showDarkApp(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.rememberAppearance(Appearance.dark);
  await world.openApp(_tasksPage);
}

Future<void> _pointAtSideMenu(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) => _pointAt(world, _findRailText(AppSection.skills.label));

Future<void> _pointAtDropdown(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final WidgetTester tester = world.tester;
  await openBoxMenu(tester, box: agonBox, menuLabel: effortMenuLabel);
  final SelectOptionTile<Object?> unselectedTile = tester
      .widgetList<SelectOptionTile<Object?>>(
        find.byWidgetPredicate(
          (Widget widget) => widget is SelectOptionTile<Object?>,
        ),
      )
      .firstWhere((SelectOptionTile<Object?> tile) => !tile.isSelected);

  await _pointAt(
    world,
    find.descendant(
      of: find.byWidget(unselectedTile),
      matching: find.text(unselectedTile.option.label),
    ),
  );
}

Future<void> _pointAtTask(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder row = find.byType(TaskRow).first;
  final TaskRow task = world.tester.widget(row);
  await _pointAt(
    world,
    find.descendant(of: row, matching: find.text(task.listed.task.title)),
  );
}

Future<void> _checkMarked(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.pointedFillsAfter, world.pointedFillsBefore + 1);
}

Future<void> _checkSelected(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(_tasksPage);
  final RailLink link = world.tester.widget(
    _findRailLink(captures.texts.single),
  );
  expect(link.selection.isSelected, isTrue);
}

Future<void> _pointAtNamedEntry(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) => _pointAt(world, _findRailText(captures.texts.single));

Future<void> _checkSelectedColor(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder link = _findRailLink(captures.texts.single);
  final AppColors colors = world.tester.element(link).colors;
  final Material background = world.tester.widget(
    find.descendant(of: link, matching: find.byType(Material)),
  );

  expect(world.pointedFillsAfter, world.pointedFillsBefore + 1);
  expect(background.color, colors.actionTint);
  expect(colors.pointedFill.a, lessThan(1));
}
