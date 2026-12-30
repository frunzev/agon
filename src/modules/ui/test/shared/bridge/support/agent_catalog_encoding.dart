import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';

JsonObject encodeAgentCatalog(AgentCatalog catalog) {
  return <String, Object?>{
    'agents': encodeEach(catalog.offers, _encodeAgentOffer),
  };
}

JsonObject _encodeAgentOffer(AgentOffer offer) {
  return <String, Object?>{
    'agent': offer.agent.wireName,
    'name': offer.name,
    'models': encodeEach(offer.models, _encodeAgentModel),
    'default_model': offer.defaultModel,
    'efforts': encodeEach(offer.efforts, _encodeEffortLevel),
  };
}

JsonObject _encodeAgentModel(AgentModel model) {
  return <String, Object?>{
    'identifier': model.identifier,
    'name': model.name,
    'detail': model.detail,
  };
}

JsonObject _encodeEffortLevel(EffortLevel level) {
  return <String, Object?>{
    'value': level.effort.wireName,
    'name': level.name,
    'detail': level.detail,
  };
}
