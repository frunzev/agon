import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/rules/naming.dart';
import 'package:agent_orchestration/shared/data/rules/workflow_records.dart';

import '../rules/workflow_problems.dart';
import 'record_additions.dart';

String identifyWorkflow(Workflow workflow) => workflow.id.value;

String identifyChangedWorkflow(WorkflowChange change) {
  return change.workflowId.value;
}

void refuseWorkflowProblem(Workflow workflow, String? problem) {
  if (problem != null) {
    throw PeopleFacingRefusal(problem);
  }
}

void refuseWorkflowUploadProblem(Workflow workflow) {
  final String? problem =
      describeNameProblem(workflow.name) ?? describeWorkflowProblem(workflow);
  refuseWorkflowProblem(workflow, problem);
}

void refuseDuplicateWorkflowRecords({
  required List<Workflow> workflows,
  required List<WorkflowChange> changes,
}) {
  refuseDuplicateIdentifiers(
    workflows,
    identify: identifyWorkflow,
    kind: workflowKind,
  );
  refuseDuplicateIdentifiers(
    changes,
    identify: identifyChangedWorkflow,
    kind: workflowChangeKind,
  );
}

WorkflowChange? findChangeOfListed({
  required List<WorkflowChange> changes,
  required List<Workflow> listedWorkflows,
  required WorkflowId workflowId,
}) {
  final bool isListed = listedWorkflows.any(
    (Workflow listed) => listed.id == workflowId,
  );
  if (!isListed) {
    return null;
  }
  return findChangeOf(changes, workflowId);
}
