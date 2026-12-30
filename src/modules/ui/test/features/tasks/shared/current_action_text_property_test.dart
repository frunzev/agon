import 'dart:math';

import 'package:agent_orchestration/features/tasks/shared/current_action_text.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/logged_calls.dart';
import '../../../support/random_inputs.dart';
import '../../../support/run_copies.dart';
import '../start_task/random_listed_tasks.dart';

const Map<String, String> _verbs = <String, String>{
  'Ran': 'Running',
  'Edited': 'Editing',
  'Wrote': 'Writing',
  'Read': 'Reading',
  'Searched': 'Searching',
  'Fetched': 'Fetching',
};

void main() {
  test('test_describe_ongoing_action_property_keeps_what_is_acted_on', () {
    final Random random = seededRandom(210011);

    for (int i = 0; i < propertyIterations; i += 1) {
      final MapEntry<String, String> verb = pickOne(
        random,
        _verbs.entries.toList(),
      );
      final String object = randomText(random);

      expect(
        describeOngoingAction('${verb.key} $object'),
        '${verb.value} $object',
      );
    }
  });

  test('test_describe_ongoing_action_property_other_words_stay_the_same', () {
    final Random random = seededRandom(210013);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String action = 'Unknown${randomText(random)}';

      expect(describeOngoingAction(action), action);
    }
  });

  test('test_describe_current_action_property_tells_the_last_call', () {
    final Random random = seededRandom(210012);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = randomListedTask(random, i);
      final Run base = randomListedRun(random, task, 0);
      final RunStep step = pickOne(random, base.steps);
      final Run run = copyRunWithLog(base, <LogLine>[
        logCall(stepName: step.name, text: 'Read first.txt'),
        logCall(stepName: step.name, text: 'Ran last $i'),
        logCall(stepName: '${step.name} of another', text: 'Read other.txt'),
      ]);

      final String? action = describeCurrentAction(run: run, step: step);

      final bool isWorking = step.status == StepStatus.running;
      expect(action, isWorking ? 'Running last $i' : isNull);
    }
  });
}
