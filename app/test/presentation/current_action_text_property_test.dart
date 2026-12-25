import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/presentation/current_action_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../screens/tasks/random_listed_tasks.dart';
import '../support/random_inputs.dart';
import '../support/run_copies.dart';

const Map<String, String> _verbs = <String, String>{
  'Ran': 'Running',
  'Edited': 'Editing',
  'Wrote': 'Writing',
  'Read': 'Reading',
  'Searched': 'Searching',
  'Fetched': 'Fetching',
};

LogLine _logCall(String stepName, String text) {
  return LogLine(
    at: galleryNow,
    stepName: stepName,
    text: text,
    isError: false,
    toolActivity: ToolCall(
      callId: text,
      toolName: 'Bash',
      input: text,
      fileChanges: const <FileChange>[],
    ),
  );
}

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
        _logCall(step.name, 'Read first.txt'),
        _logCall(step.name, 'Ran last $i'),
        _logCall('${step.name} of another agent', 'Read other.txt'),
      ]);

      final String? action = describeCurrentAction(run: run, step: step);

      final bool isWorking = step.status == StepStatus.running;
      expect(action, isWorking ? 'Running last $i' : isNull);
    }
  });
}
