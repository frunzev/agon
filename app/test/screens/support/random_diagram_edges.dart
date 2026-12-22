import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';

import '../../support/random_branching_workflows.dart';
import '../../support/random_inputs.dart';

DiagramEdge? pickRandomEdgeOrNothing(Random random) {
  final Workflow workflow = randomBranchingWorkflow(random);
  final List<DiagramEdge> edges = describeDiagramEdges(
    agents: workflow.agents,
    connections: workflow.connections,
    selected: null,
    drawnLoop: null,
  );
  if (edges.isEmpty || random.nextBool()) {
    return null;
  }
  return pickOne(random, edges);
}
