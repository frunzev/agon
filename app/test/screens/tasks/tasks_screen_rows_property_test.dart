import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/gallery/gallery_devices.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/rules/kept_branches.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/doer_text.dart';
import 'package:agent_orchestration/screens/shared/status_labels.dart';
import 'package:agent_orchestration/screens/tasks/task_row.dart';
import 'package:agent_orchestration/widgets/lists/item_action.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/status_label.dart';

import '../../support/random_inputs.dart';
import 'opened_random_tasks_pages.dart';
import 'random_listed_tasks.dart';

final DeviceNames _deviceNames = DeviceNames(galleryDevices);

List<KeptBranch> _findExpectedKeptBranches(TasksScene scene, Task task) {
  final Run? latest = findLatestRun(scene, task);
  if (latest == null) {
    return const <KeptBranch>[];
  }
  final List<ApprovalRequest> approvals = scene.dependencies.approvalRepository
      .listApprovals();
  return findKeptBranches(run: latest, approvals: approvals);
}

String _readStatus(ListRowData row) => (row.end! as StatusLabel).text;

typedef _ShownTaskRowCheck = void Function(
  TasksScene scene,
  ListRowData row,
  Task task,
);

Future<void> _expectEveryShownTaskRow(
  WidgetTester tester, {
  required int seed,
  required _ShownTaskRowCheck check,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final OpenedTasksPage opened = await openRandomTasksPage(tester, random);

    for (final ShownTaskRow shown in pairShownTaskRows(tester, opened.scene)) {
      check(opened.scene, shown.row, shown.task);
    }
  }
}

void _expectStartCellFollowsLatestRun(
  TasksScene scene,
  ListRowData row,
  Task task,
) {
  final Run? latest = findLatestRun(scene, task);
  final ListRowData expected = buildTaskRow(
    task: task,
    latestRun: latest,
    projectName: '',
    doerLabel: '',
    keptBranches: const <KeptBranch>[],
    deviceNames: _deviceNames,
    now: galleryNow,
    onTap: () {},
    menuActions: const <ItemAction>[],
  );
  final Text shownStart = row.meta[1] as Text;
  final Text expectedStart = expected.meta[1] as Text;
  expect(shownStart.data, expectedStart.data);
}

void _expectSubtitleNamesProjectAndDoer(
  TasksScene scene,
  ListRowData row,
  Task task,
) {
  final String projectName = scene.dependencies.projectRepository
      .findProject(task.projectId)
      .name;
  final String doer = describeDoer(
    task.doer,
    scene.dependencies.workflowRepository.listWorkflows(),
  );
  final ListRowMain main = row.main as ListRowMain;
  expect(main.subtitle.single.text, startsWith('$projectName · $doer'));
}

void _expectNotPushedOnlyWhenBranchesKept(
  TasksScene scene,
  ListRowData row,
  Task task,
) {
  final bool isKept = _findExpectedKeptBranches(scene, task).isNotEmpty;
  expect(_readStatus(row) == 'Not pushed', isKept);
}

void _expectPlainStatusWithoutKeptBranches(
  TasksScene scene,
  ListRowData row,
  Task task,
) {
  if (_findExpectedKeptBranches(scene, task).isNotEmpty) {
    return;
  }
  expect(_readStatus(row), buildTaskStatusLabel(task.status).text);
}

void _expectNotPushedOnlyAfterDoneLatestRun(
  TasksScene scene,
  ListRowData row,
  Task task,
) {
  final Run? latest = findLatestRun(scene, task);
  final bool isLatestDone = latest?.status == RunStatus.done;
  if (!isLatestDone) {
    expect(_readStatus(row), isNot('Not pushed'));
  }
}

void main() {
  testWidgets(
    'test_tasks_screen_build_row_property_cells_describe_the_latest_run',
    (WidgetTester tester) async {
      await _expectEveryShownTaskRow(
        tester,
        seed: 116301,
        check: _expectStartCellFollowsLatestRun,
      );
    },
  );

  testWidgets(
    'test_tasks_screen_build_row_property_subtitle_names_project_and_doer',
    (WidgetTester tester) async {
      await _expectEveryShownTaskRow(
        tester,
        seed: 116302,
        check: _expectSubtitleNamesProjectAndDoer,
      );
    },
  );

  testWidgets(
    'test_tasks_screen_build_row_property_runs_on_follows_latest_runner',
    (WidgetTester tester) async {
      final Random random = seededRandom(116303);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final OpenedTasksPage opened = await openRandomTasksPage(
          tester,
          random,
        );
        final TasksScene scene = opened.scene;

        for (final Task task in scene.tasks.listTasks()) {
          final List<TextSegment> segments = describeTaskRunsOn(
            task: task,
            latestRun: findLatestRun(scene, task),
            deviceNames: _deviceNames,
          );
          final String expected = <String>[
            for (final TextSegment segment in segments) segment.text,
          ].join();
          expect(find.text(expected, findRichText: true), findsWidgets);
        }
      }
    },
  );

  testWidgets(
    'test_tasks_screen_find_kept_branches_property_denied_not_pushed',
    (WidgetTester tester) async {
      await _expectEveryShownTaskRow(
        tester,
        seed: 116304,
        check: _expectNotPushedOnlyWhenBranchesKept,
      );
    },
  );

  testWidgets(
    'test_tasks_screen_find_kept_branches_property_otherwise_plain_status',
    (WidgetTester tester) async {
      await _expectEveryShownTaskRow(
        tester,
        seed: 116305,
        check: _expectPlainStatusWithoutKeptBranches,
      );
    },
  );

  testWidgets(
    'test_tasks_screen_find_kept_branches_property_only_done_latest',
    (WidgetTester tester) async {
      await _expectEveryShownTaskRow(
        tester,
        seed: 116306,
        check: _expectNotPushedOnlyAfterDoneLatestRun,
      );
    },
  );
}
