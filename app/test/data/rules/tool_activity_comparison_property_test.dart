import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/data/rules/tool_activity_comparison.dart';

import '../../bridge/support/hostile_texts.dart';
import '../../support/random_inputs.dart';
import '../models/support/random_tool_activities.dart';

const String _changeMark = '\u0000changed';

ToolActivity? _copyActivity(ToolActivity? activity) {
  switch (activity) {
    case null:
      return null;
    case ToolCall():
      return ToolCall(
        callId: activity.callId,
        toolName: activity.toolName,
        input: activity.input,
        fileChanges: <FileChange>[
          for (final FileChange change in activity.fileChanges)
            FileChange(
              path: change.path,
              oldText: change.oldText,
              newText: change.newText,
            ),
        ],
      );
    case ToolOutput():
      return ToolOutput(callId: activity.callId, text: activity.text);
  }
}

ToolCall _changeOneCallField(Random random, ToolCall call) {
  final int field = random.nextInt(call.fileChanges.isEmpty ? 4 : 5);
  final List<FileChange> changes = <FileChange>[...call.fileChanges];
  if (field == 4) {
    final int index = random.nextInt(changes.length);
    final FileChange original = changes[index];
    changes[index] = FileChange(
      path: original.path,
      oldText: original.oldText,
      newText: '${original.newText}$_changeMark',
    );
  }
  if (field == 3) {
    changes.add(randomFileChange(random));
  }
  return ToolCall(
    callId: field == 0 ? '${call.callId}$_changeMark' : call.callId,
    toolName: field == 1 ? '${call.toolName}$_changeMark' : call.toolName,
    input: field == 2 ? '${call.input}$_changeMark' : call.input,
    fileChanges: changes,
  );
}

ToolOutput _changeOneOutputField(Random random, ToolOutput output) {
  if (random.nextBool()) {
    return ToolOutput(
      callId: '${output.callId}$_changeMark',
      text: output.text,
    );
  }
  return ToolOutput(callId: output.callId, text: '${output.text}$_changeMark');
}

void main() {
  test('test_is_same_tool_activity_property_copies_are_the_same', () {
    final Random random = seededRandom(75001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToolActivity? activity = randomToolActivity(random);

      expect(isSameToolActivity(activity, _copyActivity(activity)), isTrue);
    }
  });

  test('test_is_same_tool_activity_property_any_changed_field_differs', () {
    final Random random = seededRandom(75002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToolCall call = randomToolCall(
        random,
        callId: randomHostileText(random),
      );
      final ToolOutput output = randomToolOutput(
        random,
        callId: randomHostileText(random),
      );

      expect(
        isSameToolActivity(call, _changeOneCallField(random, call)),
        isFalse,
      );
      expect(
        isSameToolActivity(output, _changeOneOutputField(random, output)),
        isFalse,
      );
    }
  });

  test('test_is_same_tool_activity_property_kinds_never_match', () {
    final Random random = seededRandom(75003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String callId = randomHostileText(random);
      final ToolCall call = randomToolCall(random, callId: callId);
      final ToolOutput output = randomToolOutput(random, callId: callId);

      expect(isSameToolActivity(call, output), isFalse);
      expect(isSameToolActivity(output, call), isFalse);
      expect(isSameToolActivity(call, null), isFalse);
      expect(isSameToolActivity(null, output), isFalse);
    }
  });

  test('test_is_same_tool_activity_property_is_symmetric', () {
    final Random random = seededRandom(75004);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToolActivity? first = randomToolActivity(random);
      final ToolActivity? second = random.nextBool()
          ? _copyActivity(first)
          : randomToolActivity(random);

      expect(
        isSameToolActivity(first, second),
        isSameToolActivity(second, first),
      );
    }
  });
}
