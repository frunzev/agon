import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';

const String workflowKind = 'workflow';
const String workflowChangeKind = 'workflow change';

Workflow findWorkflowIn(List<Workflow> workflows, WorkflowId workflowId) {
  return findRecord(
    workflows,
    matches: (Workflow workflow) => workflow.id == workflowId,
    kind: workflowKind,
    identifier: workflowId.value,
  );
}

WorkflowChange? findChangeOf(
  List<WorkflowChange> changes,
  WorkflowId workflowId,
) {
  for (final WorkflowChange change in changes) {
    if (change.workflowId == workflowId) {
      return change;
    }
  }
  return null;
}

void refuseMissingChange(WorkflowChange? change, WorkflowId workflowId) {
  if (change == null) {
    throw RecordNotFound(
      kind: workflowChangeKind,
      identifier: workflowId.value,
    );
  }
}
