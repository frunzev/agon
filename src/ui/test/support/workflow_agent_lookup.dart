import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

extension WorkflowAgentLookup on Workflow {
  WorkflowAgent findAgent(WorkflowAgentId agentId) {
    final WorkflowAgent? agent = findAgentIfPresent(agentId);
    if (agent == null) {
      throw StateError('Workflow $name has no agent $agentId');
    }
    return agent;
  }
}
