import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';

import '../../../support/app_harness.dart';

Future<void> tapDiagramEdgeLabel(
  WidgetTester tester, {
  required Workflow workflow,
  required AgentConnection connection,
}) async {
  final List<DiagramEdge> edges = describeDiagramEdges(
    agents: workflow.agents,
    connections: workflow.connections,
    selected: null,
    drawnLoop: null,
  );
  final DiagramEdge edge = edges.firstWhere(
    (DiagramEdge candidate) => candidate.connection.joinsSameSteps(connection),
  );
  final RenderBox diagram = tester.renderObject<RenderBox>(
    find.byType(WorkflowDiagram),
  );
  await tester.tapAt(diagram.localToGlobal(findLabelCentre(edge.route)));
  await pumpFrames(tester);
}
