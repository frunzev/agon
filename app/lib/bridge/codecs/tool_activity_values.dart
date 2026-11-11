import 'package:agent_orchestration/bridge/codecs/json_values.dart';

const String toolCallField = 'tool_call';
const String toolOutputField = 'tool_output';

sealed class ToolActivity implements JsonEncodable {
  const ToolActivity();
}

final class FileChange implements JsonEncodable {
  const FileChange({
    required this.path,
    required this.oldText,
    required this.newText,
  });

  factory FileChange.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return FileChange(
      path: readField(fields, 'path', decodeText),
      oldText: readField(fields, 'old_text', decodeText),
      newText: readField(fields, 'new_text', decodeText),
    );
  }

  final String path;
  final String oldText;
  final String newText;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'path': path,
      'old_text': oldText,
      'new_text': newText,
    };
  }
}

final class ToolCall extends ToolActivity {
  ToolCall({
    required this.callId,
    required this.toolName,
    required this.input,
    required List<FileChange> fileChanges,
  }) : fileChanges = List<FileChange>.unmodifiable(fileChanges);

  factory ToolCall.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return ToolCall(
      callId: readField(fields, 'call_id', decodeText),
      toolName: readField(fields, 'tool', decodeText),
      input: readField(fields, 'input', decodeText),
      fileChanges: readListField(fields, 'file_changes', FileChange.fromJson),
    );
  }

  final String callId;
  final String toolName;
  final String input;
  final List<FileChange> fileChanges;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'call_id': callId,
      'tool': toolName,
      'input': input,
      'file_changes': encodeList(fileChanges),
    };
  }
}

final class ToolOutput extends ToolActivity {
  const ToolOutput({required this.callId, required this.text});

  factory ToolOutput.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return ToolOutput(
      callId: readField(fields, 'call_id', decodeText),
      text: readField(fields, 'text', decodeText),
    );
  }

  final String callId;
  final String text;

  @override
  JsonObject toJson() {
    return <String, Object?>{'call_id': callId, 'text': text};
  }
}

ToolActivity? readToolActivity(JsonObject fields) {
  final ToolCall? toolCall = readOptionalField(
    fields,
    toolCallField,
    ToolCall.fromJson,
  );
  final ToolOutput? toolOutput = readOptionalField(
    fields,
    toolOutputField,
    ToolOutput.fromJson,
  );
  if (toolCall != null && toolOutput != null) {
    throw const FormatException(
      'a log line holds a tool call and a tool output at once',
    );
  }
  return toolCall ?? toolOutput;
}

JsonObject writeToolActivity(ToolActivity? activity) {
  return <String, Object?>{
    toolCallField: activity is ToolCall ? activity.toJson() : null,
    toolOutputField: activity is ToolOutput ? activity.toJson() : null,
  };
}
