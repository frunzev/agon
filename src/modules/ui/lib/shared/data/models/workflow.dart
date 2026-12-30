import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/models/step_kind.dart';
import 'package:agent_orchestration/shared/data/models/step_limits.dart';
import 'package:flutter/foundation.dart';

export 'package:agent_orchestration/shared/data/models/agent_kind.dart';
export 'package:agent_orchestration/shared/data/models/signature_state.dart';
export 'package:agent_orchestration/shared/data/models/step_kind.dart';
export 'package:agent_orchestration/shared/data/models/workflow_change.dart';

@immutable
final class CanvasPosition {
  CanvasPosition({required this.horizontal, required this.vertical}) {
    if (!horizontal.isFinite || !vertical.isFinite) {
      throw ArgumentError(
        'a canvas position needs finite coordinates, '
        'found $horizontal and $vertical',
      );
    }
  }

  final double horizontal;
  final double vertical;

  @override
  bool operator ==(Object other) {
    return other is CanvasPosition &&
        other.horizontal == horizontal &&
        other.vertical == vertical;
  }

  @override
  int get hashCode => Object.hash(horizontal, vertical);
}

@immutable
final class WorkflowAgent {
  WorkflowAgent({
    required this.id,
    required this.name,
    required this.stepKind,
    required this.kind,
    required this.task,
    required this.runsOn,
    required List<SkillId> skills,
    required this.usesAutomaticSkills,
    required this.approvalPolicy,
    required this.position,
    this.subscriptionNumber = firstSubscriptionNumber,
    this.model,
    this.effort,
    this.limits = const StepLimits.none(),
  }) : skills = List<SkillId>.unmodifiable(skills);

  final WorkflowAgentId id;
  final String name;
  final StepKind stepKind;
  final AgentKind? kind;
  final String task;
  final RunnerTarget runsOn;
  final List<SkillId> skills;
  final bool usesAutomaticSkills;
  final ApprovalPolicy? approvalPolicy;
  final CanvasPosition position;
  final int subscriptionNumber;
  final String? model;
  final AgentEffort? effort;
  final StepLimits limits;

  AgentChoice? get choice {
    final AgentKind? agent = kind;
    if (agent == null) {
      return null;
    }
    return AgentChoice(
      agent: agent,
      subscriptionNumber: subscriptionNumber,
      model: model,
      effort: effort,
    );
  }

  WorkflowAgent withChoice(AgentChoice choice) {
    return _copyWithSettings(choice: choice, approvalPolicy: approvalPolicy);
  }

  WorkflowAgent withApprovalPolicy(ApprovalPolicy? approvalPolicy) {
    return _copyWithSettings(choice: choice, approvalPolicy: approvalPolicy);
  }

  WorkflowAgent _copyWithSettings({
    required AgentChoice? choice,
    required ApprovalPolicy? approvalPolicy,
  }) {
    return WorkflowAgent(
      id: id,
      name: name,
      stepKind: stepKind,
      kind: choice?.agent,
      task: task,
      runsOn: runsOn,
      skills: skills,
      usesAutomaticSkills: usesAutomaticSkills,
      approvalPolicy: approvalPolicy,
      position: position,
      subscriptionNumber:
          choice?.subscriptionNumber ?? firstSubscriptionNumber,
      model: choice?.model,
      effort: choice?.effort,
      limits: limits,
    );
  }

  WorkflowAgent copyWith({
    String? name,
    AgentKind? kind,
    String? task,
    RunnerTarget? runsOn,
    List<SkillId>? skills,
    bool? usesAutomaticSkills,
    CanvasPosition? position,
  }) {
    final bool keepsAgent = kind == null || kind == this.kind;
    return WorkflowAgent(
      id: id,
      name: name ?? this.name,
      stepKind: stepKind,
      kind: kind ?? this.kind,
      task: task ?? this.task,
      runsOn: runsOn ?? this.runsOn,
      skills: skills ?? this.skills,
      usesAutomaticSkills: usesAutomaticSkills ?? this.usesAutomaticSkills,
      approvalPolicy: approvalPolicy,
      position: position ?? this.position,
      subscriptionNumber: keepsAgent
          ? subscriptionNumber
          : firstSubscriptionNumber,
      model: keepsAgent ? model : null,
      effort: keepsAgent ? effort : null,
      limits: limits,
    );
  }

  @override
  bool operator ==(Object other) {
    return other is WorkflowAgent &&
        other.id == id &&
        other.name == name &&
        other.stepKind == stepKind &&
        other.kind == kind &&
        other.task == task &&
        other.runsOn == runsOn &&
        listEquals(other.skills, skills) &&
        other.usesAutomaticSkills == usesAutomaticSkills &&
        other.approvalPolicy == approvalPolicy &&
        other.position == position &&
        other.subscriptionNumber == subscriptionNumber &&
        other.model == model &&
        other.effort == effort &&
        other.limits == limits;
  }

  @override
  int get hashCode => Object.hash(
    id,
    name,
    stepKind,
    kind,
    task,
    runsOn,
    Object.hashAll(skills),
    usesAutomaticSkills,
    approvalPolicy,
    position,
    subscriptionNumber,
    model,
    effort,
    limits,
  );
}

@immutable
final class AgentConnection {
  const AgentConnection({
    required this.from,
    required this.to,
    required this.condition,
    required this.roundLimit,
  });

  final WorkflowAgentId from;
  final WorkflowAgentId to;
  final String? condition;
  final int? roundLimit;

  bool get isLoop => roundLimit != null;

  bool joinsSameSteps(AgentConnection other) {
    return other.from == from && other.to == to;
  }

  @override
  bool operator ==(Object other) {
    return other is AgentConnection &&
        joinsSameSteps(other) &&
        other.condition == condition &&
        other.roundLimit == roundLimit;
  }

  @override
  int get hashCode => Object.hash(from, to, condition, roundLimit);
}

final class WorkflowSignature {
  WorkflowSignature({
    required this.signedBy,
    required List<int> signature,
    required this.signedDocument,
    required this.signedAt,
  }) : signature = List<int>.unmodifiable(signature);

  final DeviceId signedBy;
  final List<int> signature;
  final String signedDocument;
  final DateTime? signedAt;
}

final class Workflow {
  Workflow({
    required this.id,
    required this.name,
    required this.availability,
    required List<WorkflowAgent> agents,
    required List<AgentConnection> connections,
    required this.signature,
    this.fingerprint = '',
  }) : agents = List<WorkflowAgent>.unmodifiable(agents),
       connections = List<AgentConnection>.unmodifiable(connections);

  final WorkflowId id;
  final String name;
  final WorkspaceScope availability;
  final List<WorkflowAgent> agents;
  final List<AgentConnection> connections;
  final WorkflowSignature? signature;
  final String fingerprint;

  WorkflowAgent? findAgentIfPresent(WorkflowAgentId agentId) {
    for (final WorkflowAgent agent in agents) {
      if (agent.id == agentId) {
        return agent;
      }
    }
    return null;
  }

  Workflow withAgent(WorkflowAgent changedAgent) {
    return Workflow(
      id: id,
      name: name,
      availability: availability,
      agents: <WorkflowAgent>[
        for (final WorkflowAgent agent in agents)
          if (agent.id == changedAgent.id) changedAgent else agent,
      ],
      connections: connections,
      signature: signature,
      fingerprint: fingerprint,
    );
  }

  Workflow withSignature(WorkflowSignature? newSignature) {
    return Workflow(
      id: id,
      name: name,
      availability: availability,
      agents: agents,
      connections: connections,
      signature: newSignature,
      fingerprint: fingerprint,
    );
  }
}
