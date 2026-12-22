import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';

import '../../support/random_inputs.dart';
import 'support/notification_counter.dart';
import 'support/task_inputs.dart';

const int _runIdChoiceCount = 4;
const int _longestSequence = 20;

RunId _pickRunId(Random random) {
  return RunId('watched-run-${random.nextInt(_runIdChoiceCount)}');
}

void _applyRandomWatchStep(Random random, FakeTaskRepository repository) {
  final RunId runId = _pickRunId(random);

  if (random.nextBool()) {
    repository.watchRun(runId);
    return;
  }
  repository.stopWatchingRun(runId);
}

void main() {
  test('test_watch_run_property_changes_no_record_and_notifies_none', () {
    final Random random = seededRandom(67203);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeTaskRepository repository = buildSeededTaskRepository(
        randomTaskSeed(random),
      );
      final List<String> before = describeTasks(repository.listTasksAndJobs());
      final NotificationCounter counter = NotificationCounter();
      repository.addListener(counter.record);

      for (int step = 0; step < _longestSequence; step += 1) {
        _applyRandomWatchStep(random, repository);
      }

      expect(describeTasks(repository.listTasksAndJobs()), before);
      expect(counter.count, 0);
    }
  });
}
