import 'dart:math';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/screens/chat/entry_file_changes.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation_entries.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../data/models/support/random_run_records.dart';
import '../../data/models/support/random_tool_activities.dart';
import '../../data/rules/support/random_file_patches.dart';
import '../../support/random_inputs.dart';
import '../task_run/support/random_step_entries.dart';

const String _callId = 'call';

FileDiff _randomDiff(Random random) {
  return randomFileDiff(random, path: 'api/${randomText(random)}');
}

ToolAnswer _answerWith(Random random, List<FileDiff> diffs) {
  final ToolOutput output = ToolOutput(
    callId: _callId,
    text: randomText(random),
    fileDiffs: diffs,
  );
  return ToolAnswer(line: buildActivityLine(random, output), output: output);
}

ToolCallEntry _callWith(Random random, ToolAnswer? answer) {
  final ToolCall call = randomToolCall(random, callId: _callId);
  final LogLine line = buildActivityLine(random, call);
  return ToolCallEntry(line: line, call: call, answer: answer);
}

void _expectDiffsShown(List<EntryFileChange> shown, List<FileDiff> diffs) {
  expect(shown, hasLength(diffs.length));
  for (int index = 0; index < diffs.length; index += 1) {
    expect(shown[index].taskPath, diffs[index].path);
    expect(shown[index].change.path, diffs[index].path);
    expect(shown[index].change.kind, diffs[index].kind);
  }
}

void main() {
  test('test_list_file_changes_property_shows_the_diffs_of_an_answer', () {
    final Random random = seededRandom(88061);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<FileDiff> diffs = <FileDiff>[
        _randomDiff(random),
        ...randomRecordsOf(random, _randomDiff),
      ];
      final ToolAnswer answer = _answerWith(random, diffs);

      _expectDiffsShown(
        listFileChanges(LoneToolOutputEntry(answer: answer)),
        diffs,
      );
      _expectDiffsShown(listFileChanges(_callWith(random, answer)), diffs);
    }
  });

  test('test_list_file_changes_property_without_diffs_shows_the_edits', () {
    final Random random = seededRandom(88062);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToolAnswer? answer = random.nextBool()
          ? null
          : _answerWith(random, const <FileDiff>[]);
      final ToolCallEntry entry = _callWith(random, answer);

      final List<EntryFileChange> shown = listFileChanges(entry);

      expect(shown, hasLength(entry.call.fileChanges.length));
      for (int index = 0; index < shown.length; index += 1) {
        expect(shown[index].taskPath, isNull);
        expect(shown[index].change.path, entry.call.fileChanges[index].path);
      }
    }
  });

  test('test_list_file_changes_property_only_tool_work_changes_files', () {
    final Random random = seededRandom(88063);

    for (int i = 0; i < propertyIterations; i += 1) {
      for (final StepConversationEntry entry in randomStepEntries(random)) {
        final bool isToolWork =
            entry is ToolCallEntry || entry is LoneToolOutputEntry;
        if (!isToolWork) {
          expect(listFileChanges(entry), isEmpty);
        }
      }
    }
  });
}
