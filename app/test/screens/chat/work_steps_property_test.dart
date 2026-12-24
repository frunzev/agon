import 'dart:math';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/screens/chat/tool_step_view.dart';
import 'package:agent_orchestration/screens/chat/work_steps.dart';
import 'package:agent_orchestration/screens/chat/work_summary.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation_entries.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../task_run/support/random_step_conversations.dart';
import '../task_run/support/random_step_entries.dart';

const int _longestWork = 6;

List<StepConversationEntry> _randomWork(Random random) {
  final DateTime startedAt = DateTime.utc(2026, 11, 8, 9);
  return <StepConversationEntry>[
    for (int i = 0; i < 1 + random.nextInt(_longestWork); i += 1)
      PlainLogEntry(
        line: LogLine(
          at: startedAt.add(Duration(minutes: i)),
          stepName: 'build',
          text: pickOne(random, <String>['Ran npm test', 'Edited lib/a.dart']),
          isError: random.nextInt(4) == 0,
          toolActivity: null,
        ),
      ),
  ];
}

void main() {
  test('test_group_folded_work_property_keeps_order_and_joins_only_work', () {
    final Random random = seededRandom(1142011);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<StepConversationEntry> entries = randomStepEntries(random);

      final List<List<StepConversationEntry>> groups = groupFoldedWork(
        entries,
      );

      expect(<StepConversationEntry>[
        for (final List<StepConversationEntry> group in groups) ...group,
      ], entries);
      for (int index = 0; index < groups.length; index += 1) {
        final bool isWork = groups[index].every(isFoldedWork);
        expect(isWork || groups[index].length == 1, isTrue);
        if (index > 0) {
          expect(isWork && groups[index - 1].every(isFoldedWork), isFalse);
        }
      }
    }
  });

  test('test_is_folded_work_property_only_work_has_steps', () {
    final Random random = seededRandom(1142012);
    for (int i = 0; i < propertyIterations; i += 1) {
      for (final StepConversationEntry entry in randomStepEntries(random)) {
        final bool showsFiles =
            entry is ToolCallEntry && entry.call.fileChanges.isNotEmpty;

        expect(
          isFoldedWork(entry),
          buildWorkSteps(entry).isNotEmpty && !showsFiles,
        );
      }
    }
  });

  test('test_build_work_steps_property_details_are_never_empty', () {
    final Random random = seededRandom(1142013);
    for (int i = 0; i < propertyIterations; i += 1) {
      for (final StepConversationEntry entry in randomStepEntries(random)) {
        for (final ToolStepView step in buildWorkSteps(entry)) {
          expect(step.details, everyElement(isNotEmpty));
        }
      }
    }
  });

  test('test_describe_work_property_counts_commands_and_tells_failure', () {
    final Random random = seededRandom(1142014);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<StepConversationEntry> work = _randomWork(random);
      final List<LogLine> lines = listShownLines(work);
      final int commandCount = lines
          .where((LogLine line) => line.text.startsWith('Ran '))
          .length;

      final String title = describeWork(work);

      final String count = commandCount == 0
          ? '${work.length} action'
          : 'Ran $commandCount command';
      expect(title, startsWith(count));
      expect(title.endsWith('failed'), lines.last.isError);
    }
  });
}
