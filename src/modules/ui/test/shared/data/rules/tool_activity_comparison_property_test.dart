import 'dart:math';

import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/data/rules/tool_activity_comparison.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/hostile_texts.dart';
import '../models/support/random_tool_activities.dart';
import 'support/random_file_patches.dart';

const String _changeMark = '\u0000changed';

const int _mostFileDiffs = 3;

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
      return ToolOutput(
        callId: activity.callId,
        text: activity.text,
        fileDiffs: <FileDiff>[
          for (final FileDiff diff in activity.fileDiffs)
            FileDiff(path: diff.path, kind: diff.kind, patch: diff.patch),
        ],
      );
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

ToolOutput _randomOutputWithDiffs(Random random) {
  final int diffCount = 1 + random.nextInt(_mostFileDiffs);
  return ToolOutput(
    callId: randomHostileText(random),
    text: randomHostileText(random),
    fileDiffs: <FileDiff>[
      for (int i = 0; i < diffCount; i += 1)
        randomFileDiff(random, path: randomText(random)),
    ],
  );
}

FileDiffKind _pickOtherKind(Random random, FileDiffKind kind) {
  return pickOne(random, <FileDiffKind>[
    for (final FileDiffKind other in FileDiffKind.values)
      if (other != kind) other,
  ]);
}

FileDiff _changeOneDiffField(Random random, FileDiff diff) {
  final int field = random.nextInt(3);
  return FileDiff(
    path: field == 0 ? '${diff.path}$_changeMark' : diff.path,
    kind: field == 1 ? _pickOtherKind(random, diff.kind) : diff.kind,
    patch: field == 2 ? '${diff.patch}$_changeMark' : diff.patch,
  );
}

ToolOutput _changeFileDiffs(Random random, ToolOutput output) {
  final List<FileDiff> diffs = <FileDiff>[...output.fileDiffs];
  if (random.nextBool()) {
    diffs.add(randomFileDiff(random, path: randomText(random)));
  } else {
    final int index = random.nextInt(diffs.length);
    diffs[index] = _changeOneDiffField(random, diffs[index]);
  }
  return ToolOutput(
    callId: output.callId,
    text: output.text,
    fileDiffs: diffs,
  );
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

  test('test_is_same_tool_activity_property_file_diffs_are_compared', () {
    final Random random = seededRandom(75005);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToolOutput output = _randomOutputWithDiffs(random);

      expect(isSameToolActivity(output, _copyActivity(output)), isTrue);
      expect(
        isSameToolActivity(output, _changeFileDiffs(random, output)),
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
