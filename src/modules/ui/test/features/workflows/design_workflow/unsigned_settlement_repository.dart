import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';

import '../../../support/screens/forwarding_workflow_repository.dart';

final class UnsignedSettlementRepository extends ForwardingWorkflowRepository {
  UnsignedSettlementRepository({
    required super.stored,
    required this.unsignedSettlements,
  });

  int unsignedSettlements;
  int settlementAttempts = 0;

  Future<Workflow> _settle(
    WorkflowId workflowId,
    Future<Workflow> Function() settleForReal,
  ) async {
    settlementAttempts += 1;
    if (unsignedSettlements == 0) {
      return await settleForReal();
    }
    unsignedSettlements -= 1;
    return stored.findWorkflow(workflowId);
  }

  @override
  Future<Workflow> signWorkflow(Workflow shown) {
    return _settle(shown.id, () => stored.signWorkflow(shown));
  }

  @override
  Future<Workflow> discardChange(WorkflowId workflowId) {
    return _settle(workflowId, () => stored.discardChange(workflowId));
  }
}
