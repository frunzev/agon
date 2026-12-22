import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';

import '../../support/random_inputs.dart';
import '../fakes/support/task_inputs.dart';
import '../models/support/run_step_fields.dart';
import 'support/run_step_pairs.dart';

const List<String> _retryableRunStatuses = <String>['failed', 'cancelled'];
const Set<StepStatus> _requeuedStepStatuses = <StepStatus>{
  StepStatus.failed,
  StepStatus.skipped,
};

Run _randomRetryableRun(Random random) {
  return buildSeededRun(
    random,
    runId: 'run-${randomText(random)}',
    taskId: TaskId('task-${randomText(random)}'),
    number: 1 + random.nextInt(500),
    status: pickOne(random, _retryableRunStatuses),
  );
}

RunChange _retryRandomRetryableRun(Random random) {
  final Run stopped = _randomRetryableRun(random);
  final Run reopened = buildRetriedRun(stopped);
  return (before: stopped, after: reopened);
}

List<Object?> _describeStep(RunStep step) {
  return <Object?>[...describeStepWithoutRounds(step), ...step.earlierRounds];
}

void main() {
  test('test_requeue_step_property_reset_steps_keep_'
      'their_results', () {
    final List<StepPair> pairs = collectRandomStepPairs(
      73301,
      _retryRandomRetryableRun,
    );

    pairs.forEach(expectStepKeptItsFindings);
  });

  test('test_requeue_stopped_steps_property_done_steps_are_'
      'unchanged', () {
    final List<StepPair> pairs = collectRandomStepPairs(
      73302,
      _retryRandomRetryableRun,
    );

    for (final StepPair pair in pairs) {
      if (pair.before.status == StepStatus.done) {
        expect(_describeStep(pair.after), _describeStep(pair.before));
      }
    }
  });

  test('test_requeue_stopped_steps_property_keeps_step_order_'
      'and_names', () {
    final List<RunChange> changes = collectRandomRunChanges(
      73303,
      _retryRandomRetryableRun,
    );

    for (final RunChange change in changes) {
      expect(change.after.steps.length, change.before.steps.length);
      for (final StepPair pair in pairStepsByPosition(change)) {
        expect(pair.after.name, pair.before.name);
        expect(pair.after.agentId, pair.before.agentId);
        expect(pair.after.runner, pair.before.runner);
      }
    }
  });

  test('test_requeue_stopped_steps_property_failed_and_skipped_steps_wait_'
      'unstarted_and_the_rest_stay', () {
    final List<StepPair> pairs = collectRandomStepPairs(
      73304,
      _retryRandomRetryableRun,
    );

    for (final StepPair pair in pairs) {
      if (_requeuedStepStatuses.contains(pair.before.status)) {
        expect(pair.after.status, StepStatus.waiting);
        expect(pair.after.startedAt, isNull);
        expect(pair.after.finishedAt, isNull);
      } else {
        expect(_describeStep(pair.after), _describeStep(pair.before));
      }
    }
  });
}
