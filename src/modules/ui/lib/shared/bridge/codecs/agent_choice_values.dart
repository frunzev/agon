import 'package:agent_orchestration/shared/bridge/codecs/agent_subscription_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';

export 'package:agent_orchestration/shared/data/models/agent_choice.dart';

const String _agentField = 'agent';
const String _modelField = 'model';
const String _effortField = 'effort';
const String _choiceField = 'choice';

String? readAgentModel(JsonObject fields) {
  return readOptionalField(fields, _modelField, decodeText);
}

AgentEffort? readAgentEffort(JsonObject fields) {
  return readOptionalField(fields, _effortField, AgentEffort.decode);
}

JsonObject writeModelAndEffort(String? model, AgentEffort? effort) {
  return <String, Object?>{
    _modelField: ?model,
    _effortField: ?effort?.wireName,
  };
}

AgentChoice decodeAgentChoice(Object? json) {
  final JsonObject fields = decodeObject(json);
  return AgentChoice(
    agent: readField(fields, _agentField, AgentKind.decode),
    subscriptionNumber: readSubscriptionNumber(fields),
    model: readAgentModel(fields),
    effort: readAgentEffort(fields),
  );
}

JsonObject encodeAgentChoice(AgentChoice choice) {
  return <String, Object?>{
    _agentField: choice.agent.wireName,
    ...writeSubscriptionNumber(choice.subscriptionNumber),
    ...writeModelAndEffort(choice.model, choice.effort),
  };
}

AgentChoice? readChoiceField(JsonObject fields) {
  return readOptionalField(fields, _choiceField, decodeAgentChoice);
}

JsonObject writeChoiceField(AgentChoice? choice) {
  return <String, Object?>{
    if (choice != null) _choiceField: encodeAgentChoice(choice),
  };
}
