import 'dart:math';

import 'package:agent_orchestration/features/tasks/start_task/task_group_section.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_row.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/agon/agon_task_view.dart';
import 'package:agent_orchestration/shared/agon/agon_typing.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';
import '../../../support/widget_harness.dart';
import 'opened_random_tasks_pages.dart';
import 'tasks_screen_scene.dart';

const double _widestNarrowWindow = 980;
const double _smallLargeWindow = 1080;

void _expectGroupOrder(WidgetTester tester) {
  for (final Element section in find.byType(TaskGroupSection).evaluate()) {
    final List<ListedTask> shown = _readListed(tester, section.widget);
    final List<int> shownOrder = <int>[
      for (final ListedTask listed in shown) listed.group.index,
    ];
    expect(shownOrder, List<int>.of(shownOrder)..sort());
  }
}

List<ListedTask> _readListed(WidgetTester tester, Widget section) {
  return <ListedTask>[
    for (final TaskRow row in tester.widgetList<TaskRow>(
      find.descendant(
        of: find.byWidget(section),
        matching: find.byType(TaskRow),
      ),
    ))
      row.listed,
  ];
}

DateTime _findShownMoment(ListedTask listed) {
  final Run? run = listed.latestRun;
  return run?.finishedAt ?? run?.startedAt ?? listed.task.createdAt;
}

void _expectNewestFirst(List<ListedTask> shown) {
  for (int index = 1; index < shown.length; index += 1) {
    final DateTime earlier = _findShownMoment(shown[index]);
    final DateTime later = _findShownMoment(shown[index - 1]);
    expect(earlier.isAfter(later), isFalse);
  }
}

bool _showsProject(WidgetTester tester, TaskRow row) {
  final Finder project = find.descendant(
    of: find.byWidget(row),
    matching: find.text(row.projectName),
  );
  return project.evaluate().isNotEmpty;
}

void main() {
  testWidgets('test_tasks_screen_property_other_views_keep_the_group_order', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270391);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedTasksPage opened = await openRandomTasksPage(tester, random);
      final AgonStage stage = opened.scene.dependencies.agonStage;
      final Task sought = pickOne(random, opened.scene.tasks.listTasks());
      final AgonTaskView view = i.isEven
          ? const TasksByProject()
          : FoundTasks(sought.title.substring(0, 1));

      final Future<void> showing = stage.showTasks(view);
      await tester.pump(measureTyping(view.words));
      await showing;
      await tester.pump();

      expect(readTaskRows(tester), isNotEmpty);
      _expectGroupOrder(tester);
      stage.showAllTasks();
      await tester.pump();
    }
  });

  testWidgets('test_tasks_screen_property_the_newest_stands_first', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270393);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await openRandomTasksPage(tester, random);

      for (final Element section in find.byType(TaskGroupSection).evaluate()) {
        _expectNewestFirst(_readListed(tester, section.widget));
      }
    }
  });

  testWidgets('test_task_row_property_columns_stand_on_a_large_window', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270392);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool isLarge = i.isEven;
      final double width = await pumpPageAtRandomWidth(
        tester,
        random,
        route: tasksRoute,
        least: isLarge ? LayoutSize.largeMinimumWidth : narrowestWidth,
        most: isLarge ? _smallLargeWindow : _widestNarrowWindow,
      );

      for (final TaskRow row in readTaskRows(tester)) {
        expect(_showsProject(tester, row), isLarge, reason: 'width $width');
      }
    }
  });
}
