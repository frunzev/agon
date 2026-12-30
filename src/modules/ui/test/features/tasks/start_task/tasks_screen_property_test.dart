import 'dart:math';

import 'package:agent_orchestration/features/tasks/start_task/task_agent.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_group_section.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_row.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_row_builder.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/listed_tasks.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import 'opened_random_tasks_pages.dart';
import 'random_listed_tasks.dart';
import 'tasks_screen_scene.dart';

const String _emptyTitle = 'No tasks yet';

void main() {
  testWidgets('test_tasks_screen_property_lists_each_task_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(116202);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TasksScene scene = buildTasksScene(random, leastTaskCount: 0);
      await openTasksPage(
        tester,
        random: random,
        dependencies: scene.dependencies,
      );

      final List<Task> listed = scene.tasks.listTasks();
      expect(
        readTaskRowTitles(tester),
        unorderedEquals(<String>[for (final Task task in listed) task.title]),
      );
      expect(find.text(_emptyTitle), findsNWidgets(listed.isEmpty ? 1 : 0));
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_tasks_screen_property_shows_no_empty_group', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(116203);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await openRandomTasksPage(tester, random);

      final List<String> labels = <String>[
        for (final TaskGroupSection group
            in tester.widgetList<TaskGroupSection>(
              find.byType(TaskGroupSection),
            ))
          group.label,
      ];
      final Set<TaskGroup> filledGroups = <TaskGroup>{
        for (final TaskRow row in readTaskRows(tester)) row.listed.group,
      };
      expect(labels, <String>[
        for (final TaskGroup group in TaskGroup.values)
          if (filledGroups.contains(group)) group.label,
      ]);
    }
  });

  testWidgets('test_tasks_screen_property_tells_agent_and_line_of_each_task', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(116204);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await openRandomTasksPage(tester, random);

      for (final TaskRow row in readTaskRows(tester)) {
        final TaskDoer doer = row.listed.task.doer;
        expect(row.line.trim(), isNotEmpty);
        if (doer is OneAgentDoer) {
          final TaskAgentLabel label = row.agent! as TaskAgentLabel;
          expect(label.choice, doer.choice);
        }
      }
    }
  });

  testWidgets('test_tasks_screen_property_try_again_runs_the_task_again', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(116205);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await openRandomTasksPage(tester, random);
      for (final TaskRow row in readTaskRows(tester)) {
        final Task task = row.listed.task;
        final Run? run = row.listed.latestRun;
        final bool canRetry =
            run != null &&
            task.status == TaskStatus.failed &&
            row.listed.question == null &&
            row.listed.approval == null;
        expect(
          find.descendant(
            of: findTaskRow(task),
            matching: find.text(tryTaskAgainLabel),
          ),
          findsNWidgets(canRetry ? 1 : 0),
        );
      }
    }
  });

  testWidgets('test_tasks_screen_property_approve_decides_the_push', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(116206);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final ApprovalRequest waiting = readListedTasks(dependencies)
          .map((ListedTask listed) => listed.approval)
          .nonNulls
          .first;
      await openTasksPage(tester, random: random, dependencies: dependencies);

      await tester.tap(find.text(approveTaskLabel).first);
      await pumpFrames(tester);

      final ApprovalRequest decided = dependencies.approvalRepository
          .listApprovals()
          .singleWhere((ApprovalRequest asked) => asked.id == waiting.id);
      expect(decided.decision!.decision, ApprovalDecision.approved);
    }
  });
}
