import 'package:agent_orchestration/data/fakes/fake_workflow_checks.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

typedef CheckedWorkflowChange = Future<Workflow> Function(
  Workflow workflow,
  String trimmedRequest,
  AgentKind agent,
);

Future<Workflow> changeWorkflowAfterChecks({
  required WorkflowId workflowId,
  required String request,
  required AgentKind agent,
  required Workflow Function(WorkflowId workflowId) findWorkflow,
  required CheckedWorkflowChange applyChange,
}) async {
  final String trimmedRequest = requireChangeRequest(request);
  final Workflow workflow = findWorkflow(workflowId);

  return await applyChange(workflow, trimmedRequest, agent);
}
