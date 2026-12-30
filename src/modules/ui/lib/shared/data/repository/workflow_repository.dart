import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter/foundation.dart';

abstract interface class WorkflowRepository implements Listenable {
  List<Workflow> listWorkflows();

  Workflow findWorkflow(WorkflowId workflowId);

  WorkflowChange? findPendingChange(WorkflowId workflowId);

  Future<Workflow> createWorkflow(Workflow unsavedWorkflow);

  Future<Workflow> saveWorkflow(Workflow workflow);

  Future<Workflow> signWorkflow(Workflow shown);

  Future<Workflow> discardChange(WorkflowId workflowId);

  Future<void> deleteWorkflow(WorkflowId workflowId);
}
