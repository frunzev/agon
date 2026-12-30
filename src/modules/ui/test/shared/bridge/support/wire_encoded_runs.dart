import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_chat_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_round_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/tool_activity_values.dart';

import 'wire_encoded_model.dart';

JsonEncodable decodeWireEncodedRun(Object? json) {
  return WireEncodedModel<Run>(model: decodeRun(json), encodeModel: encodeRun);
}

JsonEncodable decodeWireEncodedRunStep(Object? json) {
  return WireEncodedModel<RunStep>(
    model: decodeRunStep(json),
    encodeModel: encodeRunStep,
  );
}

JsonEncodable decodeWireEncodedRunFailure(Object? json) {
  return WireEncodedModel<RunFailure>(
    model: decodeRunFailure(json),
    encodeModel: encodeRunFailure,
  );
}

JsonEncodable decodeWireEncodedEarlierRound(Object? json) {
  return WireEncodedModel<EarlierRound>(
    model: decodeEarlierRound(json),
    encodeModel: encodeEarlierRound,
  );
}

JsonEncodable decodeWireEncodedRunNote(Object? json) {
  return WireEncodedModel<RunNote>(
    model: decodeRunNote(json),
    encodeModel: encodeRunNote,
  );
}

JsonEncodable decodeWireEncodedLogLine(Object? json) {
  return WireEncodedModel<LogLine>(
    model: decodeLogLine(json),
    encodeModel: encodeLogLine,
  );
}

JsonEncodable decodeWireEncodedChatMessage(Object? json) {
  return WireEncodedModel<ChatMessage>(
    model: decodeChatMessage(json),
    encodeModel: encodeChatMessage,
  );
}

JsonEncodable decodeWireEncodedFileChange(Object? json) {
  return WireEncodedModel<FileChange>(
    model: decodeFileChange(json),
    encodeModel: encodeFileChange,
  );
}

JsonEncodable decodeWireEncodedToolCall(Object? json) {
  return WireEncodedModel<ToolCall>(
    model: decodeToolCall(json),
    encodeModel: encodeToolCall,
  );
}

JsonEncodable decodeWireEncodedToolOutput(Object? json) {
  return WireEncodedModel<ToolOutput>(
    model: decodeToolOutput(json),
    encodeModel: encodeToolOutput,
  );
}
