import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/models/workflow_draft.dart';
import 'package:agent_orchestration/data/repository/workflow_repository.dart';

final class UnsignedSettlementRepository implements WorkflowRepository {
  UnsignedSettlementRepository({
    required this.stored,
    required this.unsignedSettlements,
  });

  final WorkflowRepository stored;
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
  void addListener(VoidCallback listener) => stored.addListener(listener);

  @override
  void removeListener(VoidCallback listener) {
    stored.removeListener(listener);
  }

  @override
  List<Workflow> listWorkflows() => stored.listWorkflows();

  @override
  Workflow findWorkflow(WorkflowId workflowId) {
    return stored.findWorkflow(workflowId);
  }

  @override
  WorkflowChange? findPendingChange(WorkflowId workflowId) {
    return stored.findPendingChange(workflowId);
  }

  @override
  Future<Workflow> createWorkflow(Workflow unsavedWorkflow) {
    return stored.createWorkflow(unsavedWorkflow);
  }

  @override
  Future<Workflow> saveWorkflow(Workflow workflow) {
    return stored.saveWorkflow(workflow);
  }

  @override
  Future<Workflow> signWorkflow(WorkflowId workflowId) {
    return _settle(workflowId, () => stored.signWorkflow(workflowId));
  }

  @override
  Future<Workflow> discardChange(WorkflowId workflowId) {
    return _settle(workflowId, () => stored.discardChange(workflowId));
  }

  @override
  Future<void> deleteWorkflow(WorkflowId workflowId) {
    return stored.deleteWorkflow(workflowId);
  }

  @override
  Stream<WorkflowDraftProgress> draftWorkflow(WorkflowDraft draft) {
    return stored.draftWorkflow(draft);
  }

  @override
  Future<void> stopDrafting(WorkflowDraft draft) {
    return stored.stopDrafting(draft);
  }

  @override
  Future<Workflow> changeWorkflow(
    WorkflowId workflowId,
    String request,
    AgentKind agent,
  ) {
    return stored.changeWorkflow(workflowId, request, agent);
  }

  @override
  Future<Workflow> fillAgentSettings(
    WorkflowId workflowId,
    WorkflowAgentId agentId,
  ) {
    return stored.fillAgentSettings(workflowId, agentId);
  }
}
