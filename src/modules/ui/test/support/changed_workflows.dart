import 'package:agent_orchestration/shared/data/models/workflow.dart';

extension ChangedConnection on AgentConnection {
  AgentConnection withCondition(String? nextCondition) {
    return AgentConnection(
      from: from,
      to: to,
      condition: nextCondition,
      roundLimit: roundLimit,
    );
  }

  AgentConnection withRoundLimit(int? nextRoundLimit) {
    return AgentConnection(
      from: from,
      to: to,
      condition: condition,
      roundLimit: nextRoundLimit,
    );
  }
}

extension ChangedWorkflow on Workflow {
  Workflow withName(String nextName) {
    return Workflow(
      id: id,
      name: nextName,
      availability: availability,
      agents: agents,
      connections: connections,
      signature: signature,
    );
  }

  Workflow withGraph({
    required List<WorkflowAgent> agents,
    required List<AgentConnection> connections,
  }) {
    return Workflow(
      id: id,
      name: name,
      availability: availability,
      agents: agents,
      connections: connections,
      signature: signature,
    );
  }
}
