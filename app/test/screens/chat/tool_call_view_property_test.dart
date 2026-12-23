import 'dart:math';

import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/screens/chat/file_change_view.dart';
import 'package:agent_orchestration/screens/chat/tool_call_view.dart';
import 'package:agent_orchestration/screens/chat/tool_text_block.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation_entries.dart';
import 'package:agent_orchestration/widgets/log_block.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/long_tool_texts.dart';
import 'support/tool_view_scenes.dart';

typedef _ShownCall = ({ToolCallEntry entry, double width});

Future<_ShownCall> _pumpRandomCallWithoutChanges(
  WidgetTester tester,
  Random random,
) async {
  final ToolCallEntry entry = randomCallEntry(
    random,
    fileChanges: const <FileChange>[],
  );
  final double width = await pumpAtRandomWidth(
    tester,
    random,
    ToolCallView(entry: entry),
  );
  return (entry: entry, width: width);
}

void _expectCallShownWhole(WidgetTester tester, _ShownCall call) {
  final String shown = readShownText(tester);
  expect(shown, contains(call.entry.line.text));
  expect(shown, contains(call.entry.call.input));
  expectNothingIsCutOff(tester);
  expectEveryTextInside(tester, call.width);
}

void main() {
  testWidgets('test_tool_call_view_build_property_shows_call_and_output', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(81007);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ShownCall call = await _pumpRandomCallWithoutChanges(
        tester,
        random,
      );

      final ToolAnswer? answer = call.entry.answer;
      if (answer != null) {
        expect(readShownText(tester), contains(answer.output.text));
      }
      expect(
        find.byType(ToolTextBlock),
        findsNWidgets(answer == null ? 1 : 2),
      );
      _expectCallShownWhole(tester, call);
    }
  });

  testWidgets('test_tool_call_view_build_property_changes_show_as_diffs', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(81008);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ToolCallEntry entry = randomCallEntry(
        random,
        fileChanges: <FileChange>[randomLongFileChange(random)],
      );

      await pumpAtRandomWidth(tester, random, ToolCallView(entry: entry));

      expect(
        find.byType(FileChangeView),
        findsNWidgets(entry.call.fileChanges.length),
      );
      expect(
        readShownText(tester),
        contains(entry.call.fileChanges.first.path),
      );
      expectNothingIsCutOff(tester);
    }
  });

  testWidgets('test_tool_call_view_build_property_failed_output_is_danger', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(81009);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      ToolCallEntry entry = randomCallEntry(
        random,
        fileChanges: const <FileChange>[],
      );
      while (entry.answer == null) {
        entry = randomCallEntry(random, fileChanges: const <FileChange>[]);
      }
      final ToolAnswer answer = entry.answer!;

      await pumpAtRandomWidth(tester, random, ToolCallView(entry: entry));

      final ToolTextBlock outputBlock = tester.widget<ToolTextBlock>(
        find.byType(ToolTextBlock).last,
      );
      expect(outputBlock.text, answer.output.text);
      expect(
        outputBlock.tone,
        answer.line.isError ? LineTone.danger : LineTone.normal,
      );
    }
  });

  testWidgets('test_lone_tool_output_view_build_property_shows_it_whole', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(81010);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ToolOutput output = ToolOutput(
        callId: '',
        text: randomTallText(random),
      );
      final ToolAnswer answer = ToolAnswer(
        line: buildToolLogLine(
          random,
          text: randomLongToolText(random),
          activity: output,
        ),
        output: output,
      );

      final double width = await pumpAtRandomWidth(
        tester,
        random,
        LoneToolOutputView(answer: answer),
      );

      final String shown = readShownText(tester);
      expect(shown, contains(answer.line.text));
      expect(shown, contains(output.text));
      final ToolTextBlock block = tester.widget(find.byType(ToolTextBlock));
      expect(
        block.tone,
        answer.line.isError ? LineTone.danger : LineTone.normal,
      );
      expectNothingIsCutOff(tester);
      expectEveryTextInside(tester, width);
    }
  });

  testWidgets('test_lone_tool_output_view_build_property_empty_output_hides', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(81011);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      const ToolOutput output = ToolOutput(callId: '', text: '');
      final ToolAnswer answer = ToolAnswer(
        line: buildToolLogLine(
          random,
          text: randomLongToolText(random),
          activity: output,
        ),
        output: output,
      );

      await pumpAtRandomWidth(
        tester,
        random,
        LoneToolOutputView(answer: answer),
      );

      expect(find.byType(ToolTextBlock), findsNothing);
      expect(readShownText(tester), contains(answer.line.text));
      expectNothingIsCutOff(tester);
    }
  });

  testWidgets('test_lone_tool_output_view_build_property_keeps_long_paths', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(81012);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String path = randomLongPath(random);
      final String command = randomLongCommand(random);
      final ToolOutput output = ToolOutput(
        callId: '',
        text: '$path\n${randomTextWithoutSpaces(random)}',
      );
      final ToolAnswer answer = ToolAnswer(
        line: buildToolLogLine(random, text: command, activity: output),
        output: output,
      );

      final double width = await pumpAtRandomWidth(
        tester,
        random,
        LoneToolOutputView(answer: answer),
      );

      final String shown = readShownText(tester);
      expect(shown, contains(command));
      expect(shown, contains(output.text));
      expectNothingIsCutOff(tester);
      expectEveryTextInside(tester, width);
    }
  });

  testWidgets('test_tool_call_view_build_property_long_summary_wraps_whole', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(81013);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ShownCall call = await _pumpRandomCallWithoutChanges(
        tester,
        random,
      );

      _expectCallShownWhole(tester, call);
    }
  });
}
