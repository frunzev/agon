import 'dart:math';
import 'dart:ui';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';

import '../../../support/random_inputs.dart';
import 'random_diagram_layouts.dart';

typedef RoutedEdge<Route extends EdgeRoute> = ({
  DiagramEdge edge,
  Route route,
  Rect source,
  Rect target,
});

Iterable<RoutedEdge<Route>> generateRoutedEdges<Route extends EdgeRoute>(
  Random random,
) sync* {
  for (int i = 0; i < propertyIterations; i += 1) {
    final Workflow workflow = randomDiagramWorkflow(random);

    for (final DiagramEdge edge in describeSavedEdges(workflow)) {
      final EdgeRoute route = edge.route;
      if (route is! Route) {
        continue;
      }

      yield (
        edge: edge,
        route: route,
        source: findAgentRect(workflow, edge.connection.from),
        target: findAgentRect(workflow, edge.connection.to),
      );
    }
  }
}

List<DiagramEdge> describeRandomEdgesWithDrawnLoop(Random random) {
  final Workflow workflow = randomDiagramWorkflow(random);
  final List<WorkflowAgent> agents = workflow.agents;
  final AgentConnection? drawnLoop = agents.length < 2
      ? null
      : AgentConnection(
          from: agents.last.id,
          to: agents.first.id,
          condition: null,
          roundLimit: null,
        );

  return describeDiagramEdges(
    agents: agents,
    connections: workflow.connections,
    selected: null,
    drawnLoop: drawnLoop,
  );
}
