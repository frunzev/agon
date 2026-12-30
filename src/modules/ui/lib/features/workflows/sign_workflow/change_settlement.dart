import 'package:agent_orchestration/features/workflows/design_workflow/api.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';

const String stillUnsignedExplanation =
    'The workflow is still not signed, so runners cannot use this version '
    'yet.';

typedef WorkflowChangeSettlement = Future<Workflow> Function(
  WorkflowId workflowId,
);

Future<void> settleToSignedVersion({
  required WorkflowRepository workflowRepository,
  required WorkflowId workflowId,
  required WorkflowChangeSettlement settle,
}) async {
  final Workflow settled = await settle(workflowId);
  final WorkflowChange? change = workflowRepository.findPendingChange(
    workflowId,
  );

  final SignatureState state = findSignatureState(settled, change);
  if (state != SignatureState.signed) {
    throw PeopleFacingRefusal(stillUnsignedExplanation);
  }
}
