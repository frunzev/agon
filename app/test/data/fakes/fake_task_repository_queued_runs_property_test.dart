import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/app_server_refusal.dart';
import 'package:agent_orchestration/data/rules/run_step_progress.dart';

import '../../support/random_inputs.dart';
import 'support/retryable_runs.dart';
import 'support/task_inputs.dart';
import 'support/task_rigs.dart';

const String _typePrefix = 'test_fake_task_repository';
const Set<StepStatus> _requeuedStepStatuses = <StepStatus>{
  StepStatus.failed,
  StepStatus.skipped,
};

typedef _StartedRun = ({TaskRig rig, Run started});

typedef _RetriedRun = ({TaskRig rig, Run stopped, Run retried});

Future<_StartedRun?> _startTaskOnRandomRig(Random random) async {
  final TaskRig rig = buildTaskRig(randomTaskSeed(random));
  final List<Task> startable = listStartableTasks(rig);
  if (startable.isEmpty) {
    return null;
  }
  final Run started = await rig.repository.startTask(
    pickOne(random, startable).id,
  );
  return (rig: rig, started: started);
}

Future<_RetriedRun?> _retryRunOnRandomRig(Random random) async {
  final RetryableRun? pick = pickRetryableRunOnRandomRig(random);
  if (pick == null) {
    return null;
  }
  final Run retried = await pick.rig.repository.retryRun(pick.stopped.id);
  return (rig: pick.rig, stopped: pick.stopped, retried: retried);
}

void main() {
  test('${_typePrefix}_start_task_property_runs_wait_queued_for_a_'
      'runner', () async {
    final Random random = seededRandom(90411);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _StartedRun? start = await _startTaskOnRandomRig(random);
      if (start == null) {
        continue;
      }

      expect(start.started.status, RunStatus.queued);
      expect(
        start.rig.repository.findRun(start.started.id).status,
        RunStatus.queued,
      );
      expect(
        start.rig.repository.listRuns(start.started.taskId).first.id,
        start.started.id,
      );
    }
  });

  test('${_typePrefix}_start_task_property_no_step_starts_before_a_runner_'
      'claims_it', () async {
    final Random random = seededRandom(90412);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _StartedRun? start = await _startTaskOnRandomRig(random);
      if (start == null) {
        continue;
      }

      expect(start.started.steps, isNotEmpty);
      for (final RunStep step in start.started.steps) {
        expect(step.status, StepStatus.waiting);
        expect(step.startedAt, isNull);
      }
    }
  });

  test('${_typePrefix}_start_task_property_queued_run_counts_as_running_'
      'work', () async {
    final Random random = seededRandom(90413);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _StartedRun? start = await _startTaskOnRandomRig(random);
      if (start == null) {
        continue;
      }

      expect(
        start.rig.repository.findTask(start.started.taskId).status,
        TaskStatus.running,
      );
      await expectLater(
        start.rig.repository.startTask(start.started.taskId),
        throwsA(isA<AppServerRefusal>()),
      );
    }
  });

  test('${_typePrefix}_retry_run_property_status_agrees_with_its_'
      'steps', () async {
    final Random random = seededRandom(90414);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _RetriedRun? retry = await _retryRunOnRandomRig(random);
      if (retry == null) {
        continue;
      }

      expect(retry.retried.status, deriveRunStatus(retry.retried.steps));
      expect(
        retry.rig.repository.findRun(retry.stopped.id).status,
        retry.retried.status,
      );
    }
  });

  test('${_typePrefix}_retry_run_property_only_failed_and_skipped_steps_'
      'wait_again', () async {
    final Random random = seededRandom(90415);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _RetriedRun? retry = await _retryRunOnRandomRig(random);
      if (retry == null) {
        continue;
      }

      for (int index = 0; index < retry.stopped.steps.length; index += 1) {
        final StepStatus before = retry.stopped.steps[index].status;
        final StepStatus after = retry.retried.steps[index].status;
        if (_requeuedStepStatuses.contains(before)) {
          expect(after, StepStatus.waiting);
        } else {
          expect(after, before);
        }
      }
    }
  });

  test('${_typePrefix}_retry_run_property_cancelled_fresh_runs_come_back_'
      'queued', () async {
    final Random random = seededRandom(90416);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _StartedRun? start = await _startTaskOnRandomRig(random);
      if (start == null) {
        continue;
      }
      await start.rig.repository.cancelRun(start.started.id);

      final Run retried = await start.rig.repository.retryRun(
        start.started.id,
      );

      expect(retried.status, RunStatus.queued);
      expect(
        start.rig.repository.findTask(start.started.taskId).status,
        TaskStatus.running,
      );
    }
  });
}
