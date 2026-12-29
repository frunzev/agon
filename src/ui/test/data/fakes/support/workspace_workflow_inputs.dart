import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

Workflow withAvailability(Workflow workflow, WorkspaceScope availability) {
  return Workflow(
    id: workflow.id,
    name: workflow.name,
    availability: availability,
    agents: workflow.agents,
    connections: workflow.connections,
    signature: workflow.signature,
  );
}
