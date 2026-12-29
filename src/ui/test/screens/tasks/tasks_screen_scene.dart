import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/screens/tasks/task_row.dart';
import 'package:agent_orchestration/screens/tasks/tasks_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const SectionRoute tasksRoute = SectionRoute(AppSection.tasks);

Future<AppNavigation> openTasksPage(
  WidgetTester tester, {
  required Random random,
  required AppDependencies dependencies,
}) async {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  await tester.pumpWidget(const SizedBox());
  return await pumpApp(
    tester,
    size: Size(width, desktopHeight),
    route: tasksRoute,
    dependencies: dependencies,
  );
}

List<TaskRow> readTaskRows(WidgetTester tester) {
  return tester.widgetList<TaskRow>(find.byType(TaskRow)).toList();
}

List<String> readTaskRowTitles(WidgetTester tester) {
  return <String>[
    for (final TaskRow row in readTaskRows(tester)) row.listed.task.title,
  ];
}

Finder findTaskRow(Task task) => find.byKey(ValueKey<TaskId>(task.id));

Future<void> tapTaskTitle(WidgetTester tester, String title) async {
  final Finder titleText = find.descendant(
    of: find.byType(TasksScreen),
    matching: find.text(title),
  );
  await tester.ensureVisible(titleText);
  await tester.tap(titleText);
  await pumpFrames(tester);
}
