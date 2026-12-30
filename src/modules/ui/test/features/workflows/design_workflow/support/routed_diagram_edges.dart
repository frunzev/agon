import 'dart:math';
import 'dart:ui';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_edges.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';

import '../../../../support/random_inputs.dart';
import 'random_diagram_layouts.dart';

typedef RoutedEdge<Route extends EdgeRoute> = ({
  DiagramEdge edge,
  Route route,
  Rect source,
  Rect target,
});

typedef ConnectedEdge = ({
  Workflow workflow,
  DiagramEdge edge,
  AgentConnection connection,
});

Iterable<ConnectedEdge> generateConnectedEdges(Random random) sync* {
  for (int i = 0; i < propertyIterations; i += 1) {
    final Workflow workflow = randomDiagramWorkflow(random);

    final List<DiagramEdge> edges = describeSavedEdges(workflow);
    for (int index = 0; index < edges.length; index += 1) {
      yield (
        workflow: workflow,
        edge: edges[index],
        connection: workflow.connections[index],
      );
    }
  }
}

Iterable<RoutedEdge<Route>> generateRoutedEdges<Route extends EdgeRoute>(
  Random random,
) sync* {
  for (final ConnectedEdge connected in generateConnectedEdges(random)) {
    final EdgeRoute route = connected.edge.route;
    if (route is! Route) {
      continue;
    }

    final Workflow workflow = connected.workflow;
    final AgentConnection connection = connected.connection;
    yield (
      edge: connected.edge,
      route: route,
      source: findAgentRect(workflow, connection.from),
      target: findAgentRect(workflow, connection.to),
    );
  }
}

List<DiagramEdge> describeRandomEdges(Random random) {
  final Workflow workflow = randomDiagramWorkflow(random);
  final List<WorkflowAgent> agents = workflow.agents;
  return describeDiagramEdges(
    agents: agents,
    connections: workflow.connections,
    nodeHeight: CanvasMetrics.nodeHeight,
  );
}
