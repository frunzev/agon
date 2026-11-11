import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';

sealed class StepConversationEntry {
  const StepConversationEntry();

  DateTime get at;
}

final class AgentSpeechEntry extends StepConversationEntry {
  const AgentSpeechEntry({required this.line, required this.speech});

  final LogLine line;
  final String speech;

  @override
  DateTime get at => line.at;
}

final class PlainLogEntry extends StepConversationEntry {
  const PlainLogEntry({required this.line});

  final LogLine line;

  @override
  DateTime get at => line.at;
}

final class ToolAnswer {
  const ToolAnswer({required this.line, required this.output});

  final LogLine line;
  final ToolOutput output;
}

final class ToolCallEntry extends StepConversationEntry {
  const ToolCallEntry({
    required this.line,
    required this.call,
    required this.answer,
  });

  final LogLine line;
  final ToolCall call;
  final ToolAnswer? answer;

  @override
  DateTime get at => line.at;
}

final class LoneToolOutputEntry extends StepConversationEntry {
  const LoneToolOutputEntry({required this.answer});

  final ToolAnswer answer;

  @override
  DateTime get at => answer.line.at;
}

final class PersonMessageEntry extends StepConversationEntry {
  const PersonMessageEntry({required this.message});

  final ChatMessage message;

  @override
  DateTime get at => message.at;
}

final class ToolNoteEntry extends StepConversationEntry {
  const ToolNoteEntry({required this.message});

  final ChatMessage message;

  @override
  DateTime get at => message.at;
}
