import 'dart:math';

import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../features/tasks/start_task/random_listed_tasks.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/random_inputs.dart';

OpenPersonStep _askAbout(Run run) {
  return OpenPersonStep(
    runId: run.id,
    stepName: 'review',
    question: 'Which one?',
    choices: const <String>[],
    askedAt: null,
  );
}

ApprovalRequest _askToPush(Run run) {
  return ApprovalRequest(
    id: ApprovalId('push-${run.id.value}'),
    runId: run.id,
    action: const DeployAction(target: 'production'),
    requestedBy: GalleryDeviceIds.officeServer,
    requestedAt: galleryNow,
    decision: null,
  );
}

ListedTask _randomListed(Random random, int index) {
  final Task task = randomListedTask(random, index);
  final Run? run = random.nextBool() ? randomListedRun(random, task, 0) : null;
  return describeListedTask(
    task: task,
    latestRun: run,
    approvals: <ApprovalRequest>[
      if (run != null && random.nextBool()) _askToPush(run),
    ],
    openSteps: <OpenPersonStep>[
      if (run != null && random.nextBool()) _askAbout(run),
    ],
  );
}

List<ListedTask> _randomList(Random random) {
  final int count = random.nextInt(8);
  return <ListedTask>[
    for (int index = 0; index < count; index += 1)
      _randomListed(random, index),
  ];
}

void main() {
  test('test_describe_listed_task_property_only_active_runs_wait', () {
    final Random random = seededRandom(210001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = randomListedTask(random, i);
      final Run run = randomListedRun(random, task, 0);
      final ListedTask listed = describeListedTask(
        task: task,
        latestRun: run,
        approvals: <ApprovalRequest>[_askToPush(run)],
        openSteps: <OpenPersonStep>[_askAbout(run)],
      );

      expect(listed.approval != null, isRunActive(run));
      expect(listed.question != null, isRunActive(run));
      if (isRunActive(run)) {
        expect(listed.group, TaskGroup.needsYou);
      }
    }
  });

  test('test_keep_tasks_in_group_property_every_task_is_in_one_group', () {
    final Random random = seededRandom(210002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<ListedTask> tasks = _randomList(random);

      final List<ListedTask> grouped = <ListedTask>[
        for (final TaskGroup group in TaskGroup.values)
          ...keepTasksInGroup(tasks, group),
      ];

      expect(grouped, unorderedEquals(tasks));
    }
  });

  test('test_order_newest_first_property_no_task_follows_an_older_one', () {
    final Random random = seededRandom(210005);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<ListedTask> tasks = _randomList(random);

      final List<ListedTask> ordered = orderNewestFirst(tasks);

      final List<DateTime> moments = <DateTime>[
        for (final ListedTask listed in ordered) listed.latestMoment,
      ];
      final List<DateTime> oldestFirst = List<DateTime>.of(moments)..sort();
      expect(ordered, unorderedEquals(tasks));
      expect(moments, oldestFirst.reversed);
    }
  });

  test('test_order_tasks_by_group_property_keeps_tasks_and_sorts_groups', () {
    final Random random = seededRandom(210004);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<ListedTask> tasks = _randomList(random);

      final List<ListedTask> ordered = orderTasksByGroup(tasks);

      final List<int> groupOrder = <int>[
        for (final ListedTask listed in ordered) listed.group.index,
      ];
      expect(ordered, unorderedEquals(tasks));
      expect(groupOrder, List<int>.of(groupOrder)..sort());
    }
  });

  test('test_describe_task_groups_property_counts_the_open_groups', () {
    final Random random = seededRandom(210003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<ListedTask> tasks = _randomList(random);
      final int needing = keepTasksInGroup(tasks, TaskGroup.needsYou).length;
      final int running = keepTasksInGroup(tasks, TaskGroup.running).length;

      final String summary = describeTaskGroups(tasks);

      expect(summary.contains('$needing need'), needing > 0);
      expect(summary.contains('$running running'), running > 0);
      expect(summary.isEmpty, needing == 0 && running == 0);
    }
  });
}
