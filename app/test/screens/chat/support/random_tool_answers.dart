import 'dart:math';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation_entries.dart';

import '../../../data/models/support/random_tool_activities.dart';
import '../../../data/rules/support/random_file_patches.dart';
import '../../../support/random_inputs.dart';

const String _callId = 'call';

ToolAnswer randomAnswerWith(Random random, List<FileDiff> diffs) {
  final ToolOutput output = ToolOutput(
    callId: _callId,
    text: randomText(random),
    fileDiffs: diffs,
  );
  return ToolAnswer(line: buildActivityLine(random, output), output: output);
}

ToolCallEntry randomCallAnsweredWith(Random random, ToolAnswer? answer) {
  final ToolCall call = randomToolCall(random, callId: _callId);
  final LogLine line = buildActivityLine(random, call);
  return ToolCallEntry(line: line, call: call, answer: answer);
}
