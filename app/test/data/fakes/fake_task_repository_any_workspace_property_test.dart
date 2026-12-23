import 'dart:math';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/job_inputs.dart';
import 'support/notification_counter.dart';
import 'support/watched_work_rigs.dart';
import 'support/workspace_work_picks.dart';
import 'support/workspace_work_rig.dart';

const String _typePrefix = 'test_fake_task_repository';
const int _iterations = 25;

void main() {
  test('${_typePrefix}_start_task_property_hidden_work_starts_without_'
      'showing_up', () async {
    await checkEachHiddenWorkRig(
      seed: 78001,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        final List<Task> visibleBefore = built.rig.fakeTasks.listTasks();

        final Run run = await built.rig.fakeTasks.startTask(built.hidden.id);

        expect(built.rig.fakeTasks.listRuns(built.hidden.id), <Run>[run]);
        expect(built.rig.fakeTasks.listTasks(), orderedEquals(visibleBefore));
      },
    );
  });

  test('${_typePrefix}_cancel_run_property_cancels_hidden_work', () async {
    await checkEachHiddenWorkRig(
      seed: 78002,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        final Run started = await built.rig.fakeTasks.startTask(
          built.hidden.id,
        );

        final Run cancelled = await built.rig.fakeTasks.cancelRun(started.id);

        expect(cancelled.status, RunStatus.cancelled);
        final Task stored = built.rig.fakeTasks.listTasksAndJobs().firstWhere(
          (Task task) => task.id == built.hidden.id,
        );
        expect(stored.status, TaskStatus.toDo);
      },
    );
  });

  test('${_typePrefix}_cancel_run_property_unknown_run_changes_'
      'nothing', () async {
    final Random random = seededRandom(78003);
    for (int i = 0; i < _iterations; i += 1) {
      final WorkspaceWorkRig rig = await buildWorkspaceWorkRig(random);
      final List<Task> before = rig.fakeTasks.listTasksAndJobs();

      await expectLater(
        rig.fakeTasks.cancelRun(RunId('missing-${randomText(random)}')),
        throwsA(isA<RecordNotFound>()),
      );

      expect(identical(rig.fakeTasks.listTasksAndJobs(), before), isTrue);
      await closeWorkspaceWorkRig(rig);
    }
  });

  test('${_typePrefix}_cancel_run_property_notifies_once', () async {
    await checkEachHiddenWorkRig(
      seed: 78004,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        final Run started = await built.rig.fakeTasks.startTask(
          built.hidden.id,
        );
        final NotificationCounter counter = NotificationCounter();
        built.rig.fakeTasks.addListener(counter.record);

        await built.rig.fakeTasks.cancelRun(started.id);

        expect(counter.count, 1);
      },
    );
  });

  test('${_typePrefix}_retry_run_property_reopens_hidden_work', () async {
    await checkEachHiddenWorkRig(
      seed: 78005,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        final Run started = await built.rig.fakeTasks.startTask(
          built.hidden.id,
        );
        await built.rig.fakeTasks.cancelRun(started.id);

        final Run reopened = await built.rig.fakeTasks.retryRun(started.id);

        expect(reopened.id, started.id);
        final Task stored = built.rig.fakeTasks.listTasksAndJobs().firstWhere(
          (Task task) => task.id == built.hidden.id,
        );
        expect(stored.status, TaskStatus.running);
      },
    );
  });

  test('${_typePrefix}_retry_run_property_refuses_while_another_run_is_'
      'active', () async {
    await checkEachHiddenWorkRig(
      seed: 78006,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        final Run first = await built.rig.fakeTasks.startTask(built.hidden.id);
        await built.rig.fakeTasks.cancelRun(first.id);
        await built.rig.fakeTasks.startTask(built.hidden.id);

        await expectLater(
          built.rig.fakeTasks.retryRun(first.id),
          throwsStateError,
        );
      },
    );
  });

  test('${_typePrefix}_retry_run_property_unknown_run_is_record_not_'
      'found', () async {
    final Random random = seededRandom(78007);
    for (int i = 0; i < _iterations; i += 1) {
      final WorkspaceWorkRig rig = await buildWorkspaceWorkRig(random);

      await expectLater(
        rig.fakeTasks.retryRun(RunId('missing-${randomText(random)}')),
        throwsA(isA<RecordNotFound>()),
      );
      await closeWorkspaceWorkRig(rig);
    }
  });

  test('${_typePrefix}_delete_task_property_removes_hidden_work', () async {
    await checkEachHiddenWorkRig(
      seed: 78008,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        await built.rig.fakeTasks.deleteTask(built.hidden.id);

        expect(
          describeTaskIds(built.rig.fakeTasks.listTasksAndJobs()),
          isNot(contains(built.hidden.id.value)),
        );
      },
    );
  });

  test('${_typePrefix}_delete_task_property_running_hidden_work_is_'
      'kept', () async {
    await checkEachHiddenWorkRig(
      seed: 78009,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        await built.rig.fakeTasks.startTask(built.hidden.id);
        final List<Task> before = built.rig.fakeTasks.listTasksAndJobs();

        await expectLater(
          built.rig.fakeTasks.deleteTask(built.hidden.id),
          throwsStateError,
        );

        expect(
          identical(built.rig.fakeTasks.listTasksAndJobs(), before),
          isTrue,
        );
      },
    );
  });
}
