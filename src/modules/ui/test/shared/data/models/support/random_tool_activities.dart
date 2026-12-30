import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/tool_activity_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';

import '../../../bridge/support/hostile_texts.dart';

const int _largestFileChangeCount = 3;
const int _toolActivityChoiceCount = 3;

FileChange randomFileChange(Random random) {
  return FileChange(
    path: randomHostileText(random),
    oldText: randomHostileText(random),
    newText: randomHostileText(random),
  );
}

ToolCall randomToolCall(Random random, {required String callId}) {
  final int fileChangeCount = random.nextInt(_largestFileChangeCount + 1);
  return ToolCall(
    callId: callId,
    toolName: randomHostileText(random),
    input: randomHostileText(random),
    fileChanges: <FileChange>[
      for (int i = 0; i < fileChangeCount; i += 1) randomFileChange(random),
    ],
  );
}

ToolOutput randomToolOutput(Random random, {required String callId}) {
  return ToolOutput(callId: callId, text: randomHostileText(random));
}

ToolActivity? randomToolActivity(Random random) {
  final int choice = random.nextInt(_toolActivityChoiceCount);
  final String callId = randomHostileText(random);
  if (choice == 0) {
    return null;
  }
  if (choice == 1) {
    return randomToolCall(random, callId: callId);
  }
  return randomToolOutput(random, callId: callId);
}

List<Object?> describeFileChange(FileChange change) {
  return <Object?>[change.path, change.oldText, change.newText];
}

List<Object?> describeToolActivity(ToolActivity? activity) {
  switch (activity) {
    case null:
      return const <Object?>[];
    case ToolCall():
      return <Object?>[
        'call',
        activity.callId,
        activity.toolName,
        activity.input,
        for (final FileChange change in activity.fileChanges)
          describeFileChange(change),
      ];
    case ToolOutput():
      return <Object?>['output', activity.callId, activity.text];
  }
}

node.FileChange buildNodeFileChange(FileChange change) {
  return node.FileChange(
    path: change.path,
    oldText: change.oldText,
    newText: change.newText,
  );
}

node.ToolActivity? buildNodeToolActivity(ToolActivity? activity) {
  switch (activity) {
    case null:
      return null;
    case ToolCall():
      return node.ToolCall(
        callId: activity.callId,
        toolName: activity.toolName,
        input: activity.input,
        fileChanges: <node.FileChange>[
          for (final FileChange change in activity.fileChanges)
            buildNodeFileChange(change),
        ],
      );
    case ToolOutput():
      return node.ToolOutput(callId: activity.callId, text: activity.text);
  }
}
