import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';

import '../../support/random_inputs.dart';
import 'support/retryable_runs.dart';
import 'support/task_inputs.dart';
import 'support/task_rigs.dart';

bool _canStartTaskOf(TaskRig rig, Run run) {
  final Task task = rig.repository.findTask(run.taskId);
  return canStartDoer(rig.flows, task.doer);
}

List<RunId> _listRunIds(List<Run> runs) {
  return <RunId>[for (final Run run in runs) run.id];
}

List<int> _listRunNumbers(List<Run> runs) {
  return <int>[for (final Run run in runs) run.number];
}

void main() {
  test('test_retry_run_property_reopens_the_same_run_in_place', () async {
    final Random random = seededRandom(68301);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RetryableRun? pick = pickRetryableRunOnRandomRig(random);
      if (pick == null) {
        continue;
      }
      final List<Run> runsBefore = pick.rig.repository.listRuns(
        pick.stopped.taskId,
      );

      final Run reopened = await pick.rig.repository.retryRun(pick.stopped.id);

      final List<Run> runsAfter = pick.rig.repository.listRuns(
        pick.stopped.taskId,
      );
      expect(reopened.id, pick.stopped.id);
      expect(reopened.number, pick.stopped.number);
      expect(_listRunIds(runsAfter), _listRunIds(runsBefore));
      expect(_listRunNumbers(runsAfter), _listRunNumbers(runsBefore));
      expect(pick.rig.repository.findRun(pick.stopped.id), same(reopened));
      expect(
        isRunActive(pick.rig.repository.findRun(pick.stopped.id)),
        isTrue,
      );
    }
  });

  test('test_retry_run_property_keeps_the_log_chat_and_branch', () async {
    final Random random = seededRandom(68302);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RetryableRun? pick = pickRetryableRunOnRandomRig(random);
      if (pick == null) {
        continue;
      }

      final Run reopened = await pick.rig.repository.retryRun(pick.stopped.id);

      expect(reopened.log, pick.stopped.log);
      expect(reopened.chat, pick.stopped.chat);
      expect(reopened.worktreeBranch, pick.stopped.worktreeBranch);
      expect(reopened.startedAt, pick.stopped.startedAt);
      expect(reopened.failure, isNull);
      expect(reopened.finishedAt, isNull);
    }
  });

  test(
    'test_retry_run_property_a_later_start_takes_the_next_number',
    () async {
      final Random random = seededRandom(68303);

      for (int i = 0; i < propertyIterations; i += 1) {
        final TaskRig rig = buildTaskRig(randomTaskSeed(random));
        final List<Run> retryable = <Run>[
          for (final Run run in listRetryableRuns(rig))
            if (_canStartTaskOf(rig, run)) run,
        ];
        if (retryable.isEmpty) {
          continue;
        }
        final Run before = pickOne(random, retryable);
        final int highestNumber = rig.repository
            .listRuns(before.taskId)
            .first
            .number;

        final Run reopened = await rig.repository.retryRun(before.id);
        await rig.repository.cancelRun(reopened.id);
        final Run next = await rig.repository.startTask(before.taskId);

        expect(next.number, highestNumber + 1);
        expect(next.id, isNot(before.id));
        final Task task = rig.repository.findTask(before.taskId);
        expect(task.status, TaskStatus.running);
      }
    },
  );
}
