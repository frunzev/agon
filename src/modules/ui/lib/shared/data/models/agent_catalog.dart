import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';

final class AgentModel {
  const AgentModel({
    required this.identifier,
    required this.name,
    required this.detail,
  });

  final String identifier;
  final String name;
  final String detail;
}

final class EffortLevel {
  const EffortLevel({
    required this.effort,
    required this.name,
    required this.detail,
  });

  final AgentEffort effort;
  final String name;
  final String detail;
}

final class AgentOffer {
  AgentOffer({
    required this.agent,
    required this.name,
    required List<AgentModel> models,
    required this.defaultModel,
    required List<EffortLevel> efforts,
  }) : models = List<AgentModel>.unmodifiable(models),
       efforts = List<EffortLevel>.unmodifiable(efforts);

  final AgentKind agent;
  final String name;
  final List<AgentModel> models;
  final String defaultModel;
  final List<EffortLevel> efforts;
}

final class AgentCatalog {
  AgentCatalog({required List<AgentOffer> offers})
    : offers = List<AgentOffer>.unmodifiable(offers);

  final List<AgentOffer> offers;

  AgentOffer? findOffer(AgentKind agent) {
    for (final AgentOffer offer in offers) {
      if (offer.agent == agent) {
        return offer;
      }
    }
    return null;
  }
}
