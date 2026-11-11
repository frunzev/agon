import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation_entries.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';
import 'long_tool_texts.dart';

const double textTolerance = 0.5;
const int largestBlockLines = 80;

LogLine buildToolLogLine(
  Random random, {
  required String text,
  required ToolActivity activity,
}) {
  return LogLine(
    at: DateTime.utc(2026, 11, 10, 9),
    stepName: 'build',
    text: text,
    isError: random.nextBool(),
    toolActivity: activity,
  );
}

FileChange randomLongFileChange(Random random) {
  return FileChange(
    path: randomLongPath(random),
    oldText: randomLongCommand(random),
    newText: randomLongToolText(random),
  );
}

ToolCallEntry randomCallEntry(
  Random random, {
  required List<FileChange> fileChanges,
}) {
  final String callId = 'toolu_${random.nextInt(1000)}';
  final ToolCall call = ToolCall(
    callId: callId,
    toolName: pickOne(random, <String>['Bash', 'Edit', 'Skill', 'Write']),
    input: randomLongToolText(random),
    fileChanges: fileChanges,
  );
  final ToolOutput output = ToolOutput(
    callId: callId,
    text: randomLongToolText(random),
  );
  return ToolCallEntry(
    line: buildToolLogLine(
      random,
      text: randomLongToolText(random),
      activity: call,
    ),
    call: call,
    answer: random.nextBool()
        ? null
        : ToolAnswer(
            line: buildToolLogLine(random, text: 'output', activity: output),
            output: output,
          ),
  );
}

Future<double> pumpAtRandomWidth(
  WidgetTester tester,
  Random random,
  Widget child,
) async {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  await pumpScrollableAtWidth(tester, width: width, child: child);
  return width;
}

void expectEveryTextInside(WidgetTester tester, double width) {
  for (final Element element in find.byType(RichText).evaluate()) {
    final Rect box = tester.getRect(find.byWidget(element.widget));
    expect(box.right, lessThanOrEqualTo(width + textTolerance));
  }
}

String randomTallText(Random random) {
  final int lineCount = 1 + random.nextInt(largestBlockLines);
  return <String>[
    for (int index = 0; index < lineCount; index += 1)
      'line $index ${randomLongToolText(random)}',
  ].join('\n');
}
