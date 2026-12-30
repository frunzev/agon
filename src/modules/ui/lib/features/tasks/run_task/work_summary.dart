import 'package:agent_orchestration/features/tasks/run_task/step_conversation_entries.dart';
import 'package:agent_orchestration/shared/data/rules/asked_commands.dart';
import 'package:agent_orchestration/shared/presentation/count_text.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';

const String _separator = ' · ';
const String _failedText = 'failed';

String _readLineText(StepConversationEntry entry) {
  return switch (entry) {
    PlainLogEntry() => entry.line.text,
    ToolCallEntry() => entry.line.text,
    LoneToolOutputEntry() => entry.answer.line.text,
    ToolNoteEntry() => entry.message.text,
    _ => '',
  };
}

bool _hasFailed(StepConversationEntry entry) {
  return switch (entry) {
    PlainLogEntry() => entry.line.isError,
    ToolCallEntry() => entry.line.isError || _isFailure(entry.answer),
    LoneToolOutputEntry() => _isFailure(entry.answer),
    ToolNoteEntry() => entry.message.isError,
    _ => false,
  };
}

bool _isFailure(ToolAnswer? answer) => answer != null && answer.line.isError;

DateTime _readEnd(StepConversationEntry entry) {
  if (entry is! ToolCallEntry) {
    return entry.at;
  }
  return entry.answer?.line.at ?? entry.at;
}

String _describeActions(List<StepConversationEntry> work) {
  final int commandCount = work
      .where(
        (StepConversationEntry entry) =>
            _readLineText(entry).startsWith(ranCommandPrefix),
      )
      .length;
  if (commandCount == 0) {
    return describeCount(work.length, singular: 'action', plural: 'actions');
  }
  final String commands = describeCount(
    commandCount,
    singular: 'command',
    plural: 'commands',
  );
  return '$ranCommandPrefix$commands';
}

String describeWork(List<StepConversationEntry> work) {
  final String title = _describeActions(work);
  if (_hasFailed(work.last)) {
    return '$title$_separator$_failedText';
  }

  final Duration took = _readEnd(work.last).difference(work.first.at);
  if (took.inSeconds < 1) {
    return title;
  }
  return '$title$_separator${describeStepDuration(took)}';
}
