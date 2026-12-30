import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/agent_question.dart';

export 'package:agent_orchestration/shared/data/models/agent_question.dart';

AgentQuestion decodeAgentQuestion(Object? json) {
  final JsonObject fields = decodeObject(json);
  return AgentQuestion(
    text: readField(fields, 'text', decodeText),
    choices: readListField(fields, 'choices', decodeText),
    askedAt: readField(fields, 'asked_at', decodeMoment),
  );
}

JsonObject encodeAgentQuestion(AgentQuestion question) {
  return <String, Object?>{
    'text': question.text,
    'choices': question.choices,
    'asked_at': encodeMoment(question.askedAt),
  };
}
