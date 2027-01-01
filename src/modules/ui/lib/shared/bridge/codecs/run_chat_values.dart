import 'package:agent_orchestration/shared/bridge/codecs/agent_choice_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/tool_activity_values.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';

export 'package:agent_orchestration/shared/data/models/run.dart'
    show ChatAuthor, ChatMessage, LogLine;

LogLine decodeLogLine(Object? json) {
  final JsonObject fields = decodeObject(json);
  return LogLine(
    at: readField(fields, 'at', decodeMoment),
    stepName: readField(fields, 'step_name', decodeText),
    text: readField(fields, 'text', decodeText),
    isError: readField(fields, 'is_error', decodeFlag),
    toolActivity: readToolActivity(fields),
  );
}

JsonObject encodeLogLine(LogLine line) {
  return <String, Object?>{
    'at': encodeMoment(line.at),
    'step_name': line.stepName,
    'text': line.text,
    'is_error': line.isError,
    ...writeToolActivity(line.toolActivity),
  };
}

ChatMessage decodeChatMessage(Object? json) {
  final JsonObject fields = decodeObject(json);
  return ChatMessage(
    at: readField(fields, 'at', decodeMoment),
    author: readField(fields, 'author', ChatAuthor.decode),
    text: readField(fields, 'text', decodeText),
    isError: readField(fields, 'is_error', decodeFlag),
    waitingToSend: readField(fields, 'waiting_to_send', decodeFlag),
    choice: readChoiceField(fields),
    forStep: readOptionalField(fields, 'for_step', decodeText),
    readAt: readOptionalField(fields, 'read_at', decodeMoment),
  );
}

JsonObject encodeChatMessage(ChatMessage message) {
  return <String, Object?>{
    'at': encodeMoment(message.at),
    'author': message.author.wireName,
    'text': message.text,
    'is_error': message.isError,
    'waiting_to_send': message.waitingToSend,
    'for_step': message.forStep,
    'read_at': encodeOptionalMoment(message.readAt),
    ...writeChoiceField(message.choice),
  };
}
