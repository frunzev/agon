import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

import '../support/forwarding_workflow_repository.dart';
import '../support/held_save_repositories.dart';

final class HeldWorkflowRepository extends ForwardingWorkflowRepository {
  HeldWorkflowRepository({required super.stored, required this.saveHold});

  final SaveHold saveHold;

  @override
  Future<Workflow> createWorkflow(Workflow unsavedWorkflow) {
    return saveHold.waitThenSave(() => stored.createWorkflow(unsavedWorkflow));
  }

  @override
  Future<Workflow> saveWorkflow(Workflow workflow) {
    return saveHold.waitThenSave(() => stored.saveWorkflow(workflow));
  }

  @override
  Future<Workflow> signWorkflow(WorkflowId workflowId) {
    return saveHold.waitThenSave(() => stored.signWorkflow(workflowId));
  }

  @override
  Future<Workflow> discardChange(WorkflowId workflowId) {
    return saveHold.waitThenSave(() => stored.discardChange(workflowId));
  }
}
