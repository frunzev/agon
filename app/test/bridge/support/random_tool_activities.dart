import 'dart:math';

import 'package:agent_orchestration/bridge/codecs/tool_activity_values.dart';

import '../../support/random_inputs.dart';

const int _largestFileChangeCount = 4;

FileChange randomFileChange(Random random) {
  return FileChange(
    path: randomText(random),
    oldText: randomText(random),
    newText: randomText(random),
  );
}

ToolCall randomToolCall(Random random) {
  final int fileChangeCount = random.nextInt(_largestFileChangeCount);
  return ToolCall(
    callId: randomText(random),
    toolName: randomText(random),
    input: randomText(random),
    fileChanges: <FileChange>[
      for (int i = 0; i < fileChangeCount; i += 1) randomFileChange(random),
    ],
  );
}

ToolOutput randomToolOutput(Random random) {
  return ToolOutput(callId: randomText(random), text: randomText(random));
}
