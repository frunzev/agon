import 'package:agent_orchestration/features/tasks/run_task/entry_file_changes.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_conversation_entries.dart';
import 'package:agent_orchestration/features/tasks/run_task/tool_step_view.dart';

bool isFoldedWork(StepConversationEntry entry) {
  return switch (entry) {
    PlainLogEntry() || ToolNoteEntry() => true,
    ToolCallEntry() || LoneToolOutputEntry() => listFileChanges(entry).isEmpty,
    AgentSpeechEntry() ||
    PersonMessageEntry() ||
    EarlierRoundEntry() ||
    RunNoteEntry() => false,
  };
}

List<List<StepConversationEntry>> groupFoldedWork(
  List<StepConversationEntry> entries,
) {
  final List<List<StepConversationEntry>> groups =
      <List<StepConversationEntry>>[];
  for (final StepConversationEntry entry in entries) {
    final bool continuesWork =
        isFoldedWork(entry) &&
        groups.isNotEmpty &&
        isFoldedWork(groups.last.last);
    if (continuesWork) {
      groups.last.add(entry);
    } else {
      groups.add(<StepConversationEntry>[entry]);
    }
  }
  return groups;
}

List<ToolStepView> buildWorkSteps(StepConversationEntry entry) {
  return switch (entry) {
    PlainLogEntry() => <ToolStepView>[ToolStepView(line: entry.line)],
    LoneToolOutputEntry() => <ToolStepView>[_buildAnswerStep(entry.answer)],
    ToolNoteEntry() => <ToolStepView>[
      ToolStepView(line: entry.describeAsLogLine()),
    ],
    ToolCallEntry() => _buildCallSteps(entry),
    AgentSpeechEntry() ||
    PersonMessageEntry() ||
    EarlierRoundEntry() ||
    RunNoteEntry() => const <ToolStepView>[],
  };
}

ToolStepView _buildAnswerStep(ToolAnswer answer) {
  return ToolStepView(
    line: answer.line,
    details: _keepWritten(<String>[answer.output.text]),
  );
}

List<ToolStepView> _buildCallSteps(ToolCallEntry entry) {
  final ToolAnswer? answer = entry.answer;
  final String input = entry.call.input;
  final bool isInputInLine = entry.line.text.contains(input);
  return <ToolStepView>[
    ToolStepView(
      line: entry.line,
      details: _keepWritten(<String>[
        if (!isInputInLine) input,
        if (answer != null) answer.output.text,
      ]),
    ),
    if (answer != null && answer.line.text.isNotEmpty)
      ToolStepView(line: answer.line),
  ];
}

List<String> _keepWritten(List<String> texts) {
  return <String>[
    for (final String text in texts)
      if (text.isNotEmpty) text,
  ];
}
