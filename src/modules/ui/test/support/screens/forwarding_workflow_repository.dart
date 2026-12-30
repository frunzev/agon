import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';
import 'package:flutter/foundation.dart';

abstract class ForwardingWorkflowRepository implements WorkflowRepository {
  ForwardingWorkflowRepository({required this.stored});

  final WorkflowRepository stored;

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
  Future<Workflow> signWorkflow(Workflow shown) {
    return stored.signWorkflow(shown);
  }

  @override
  Future<Workflow> discardChange(WorkflowId workflowId) {
    return stored.discardChange(workflowId);
  }

  @override
  Future<void> deleteWorkflow(WorkflowId workflowId) {
    return stored.deleteWorkflow(workflowId);
  }
}
