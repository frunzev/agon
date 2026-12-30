import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';

export 'package:agent_orchestration/shared/data/models/tool_activity.dart';

const String toolCallField = 'tool_call';
const String toolOutputField = 'tool_output';

FileChange decodeFileChange(Object? json) {
  final JsonObject fields = decodeObject(json);
  return FileChange(
    path: readField(fields, 'path', decodeText),
    oldText: readField(fields, 'old_text', decodeText),
    newText: readField(fields, 'new_text', decodeText),
  );
}

JsonObject encodeFileChange(FileChange change) {
  return <String, Object?>{
    'path': change.path,
    'old_text': change.oldText,
    'new_text': change.newText,
  };
}

ToolCall decodeToolCall(Object? json) {
  final JsonObject fields = decodeObject(json);
  return ToolCall(
    callId: readField(fields, 'call_id', decodeText),
    toolName: readField(fields, 'tool', decodeText),
    input: readField(fields, 'input', decodeText),
    fileChanges: readListField(fields, 'file_changes', decodeFileChange),
  );
}

JsonObject encodeToolCall(ToolCall call) {
  return <String, Object?>{
    'call_id': call.callId,
    'tool': call.toolName,
    'input': call.input,
    'file_changes': encodeEach(call.fileChanges, encodeFileChange),
  };
}

FileDiff decodeFileDiff(Object? json) {
  final JsonObject fields = decodeObject(json);
  return FileDiff(
    path: readField(fields, 'path', decodeText),
    kind: readField(fields, 'kind', FileDiffKind.decode),
    patch: readField(fields, 'patch', decodeText),
  );
}

JsonObject encodeFileDiff(FileDiff diff) {
  return <String, Object?>{
    'path': diff.path,
    'kind': diff.kind.wireName,
    'patch': diff.patch,
  };
}

ToolOutput decodeToolOutput(Object? json) {
  final JsonObject fields = decodeObject(json);
  return ToolOutput(
    callId: readField(fields, 'call_id', decodeText),
    text: readField(fields, 'text', decodeText),
    fileDiffs: readListFieldWhenPresent(fields, 'file_diffs', decodeFileDiff),
  );
}

JsonObject encodeToolOutput(ToolOutput output) {
  return <String, Object?>{
    'call_id': output.callId,
    'text': output.text,
    'file_diffs': encodeEach(output.fileDiffs, encodeFileDiff),
  };
}

ToolActivity? readToolActivity(JsonObject fields) {
  final ToolCall? toolCall = readOptionalField(
    fields,
    toolCallField,
    decodeToolCall,
  );
  final ToolOutput? toolOutput = readOptionalField(
    fields,
    toolOutputField,
    decodeToolOutput,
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
    toolCallField: activity is ToolCall ? encodeToolCall(activity) : null,
    toolOutputField: activity is ToolOutput
        ? encodeToolOutput(activity)
        : null,
  };
}
