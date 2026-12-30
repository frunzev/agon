import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';

import '../../../../support/workflow_design_edits.dart';

const WorkflowId unsavedWorkflowId = WorkflowId('unsaved');
const int _largestExtraAgentCount = 4;
const int _largestNameNumber = 1000;

Workflow buildUnsavedWorkflow(
  Random random, {
  required WorkspaceScope availability,
}) {
  Workflow unsaved = Workflow(
    id: unsavedWorkflowId,
    name: 'flow-${random.nextInt(_largestNameNumber)}',
    availability: availability,
    agents: const <WorkflowAgent>[],
    connections: const <AgentConnection>[],
    signature: null,
  );
  final int agentCount = 1 + random.nextInt(_largestExtraAgentCount);
  for (int i = 0; i < agentCount; i += 1) {
    unsaved = addAgent(unsaved, buildBlankAgent(unsaved));
  }
  return unsaved;
}
