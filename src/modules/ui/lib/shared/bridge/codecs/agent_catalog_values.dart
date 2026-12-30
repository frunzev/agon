import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';

export 'package:agent_orchestration/shared/data/models/agent_catalog.dart';

AgentCatalog decodeAgentCatalog(Object? json) {
  final JsonObject fields = decodeObject(json);
  return AgentCatalog(
    offers: readListField(fields, 'agents', _decodeAgentOffer),
  );
}

AgentOffer _decodeAgentOffer(Object? json) {
  final JsonObject fields = decodeObject(json);
  return AgentOffer(
    agent: readField(fields, 'agent', AgentKind.decode),
    name: readField(fields, 'name', decodeText),
    models: readListField(fields, 'models', _decodeAgentModel),
    defaultModel: readField(fields, 'default_model', decodeText),
    efforts: readListField(fields, 'efforts', _decodeEffortLevel),
  );
}

AgentModel _decodeAgentModel(Object? json) {
  final JsonObject fields = decodeObject(json);
  return AgentModel(
    identifier: readField(fields, 'identifier', decodeText),
    name: readField(fields, 'name', decodeText),
    detail: readField(fields, 'detail', decodeText),
  );
}

EffortLevel _decodeEffortLevel(Object? json) {
  final JsonObject fields = decodeObject(json);
  return EffortLevel(
    effort: readField(fields, 'value', AgentEffort.decode),
    name: readField(fields, 'name', decodeText),
    detail: readField(fields, 'detail', decodeText),
  );
}
