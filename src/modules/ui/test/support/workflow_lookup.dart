import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';

Workflow buildUnlistedWorkflow(WorkflowId workflowId) {
  return Workflow(
    id: workflowId,
    name: 'unlisted',
    availability: const AllWorkspaces(),
    agents: const <WorkflowAgent>[],
    connections: const <AgentConnection>[],
    signature: null,
  );
}

extension WorkflowLookup on WorkflowRepository {
  Workflow findShownWorkflow(WorkflowId workflowId) {
    for (final Workflow workflow in listWorkflows()) {
      if (workflow.id == workflowId) {
        return workflow;
      }
    }
    return buildUnlistedWorkflow(workflowId);
  }
}
