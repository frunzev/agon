import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/wire_named.dart';

enum AgentEffort implements WireNamed {
  low('low'),
  medium('medium'),
  high('high'),
  extraHigh('xhigh'),
  max('max');

  AgentEffort(this.wireName);

  @override
  final String wireName;

  static AgentEffort decode(Object? json) => decodeWireName(values, json);
}

@immutable
final class AgentChoice {
  const AgentChoice({required this.agent, this.model, this.effort});

  final AgentKind agent;
  final String? model;
  final AgentEffort? effort;

  AgentChoice withModel(String? nextModel) {
    return AgentChoice(agent: agent, model: nextModel, effort: effort);
  }

  AgentChoice withEffort(AgentEffort? nextEffort) {
    return AgentChoice(agent: agent, model: model, effort: nextEffort);
  }

  @override
  bool operator ==(Object other) {
    return other is AgentChoice &&
        other.agent == agent &&
        other.model == model &&
        other.effort == effort;
  }

  @override
  int get hashCode => Object.hash(agent, model, effort);
}
