import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';

import '../../node_backed/support/simulated_workflow_node.dart';
import 'workspace_inputs.dart';
import 'workspace_scope_inputs.dart';

typedef WorkflowNodeOverWorkspaces = ({
  FakeWorkspaceRepository workspaces,
  List<WorkspaceId> workspaceIds,
  SimulatedWorkflowNode simulated,
  int seededCount,
});

WorkflowNodeOverWorkspaces openWorkflowNodeOverRandomWorkspaces(
  Random random, {
  required int largestSeededCount,
}) {
  final SeededWorkspaces seeded = seedRandomWorkspaces(random);
  final SimulatedWorkflowNode simulated = SimulatedWorkflowNode(
    pollsBeforeDraftIsDone: 1,
  );
  return (
    workspaces: seeded.repository,
    workspaceIds: listWorkspaceIds(seeded.workspaces),
    simulated: simulated,
    seededCount: random.nextInt(largestSeededCount + 1),
  );
}
