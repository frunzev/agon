import 'dart:ui';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';

const double _curveMiddle = 0.5;
const String _roundLimitSymbol = '≤';
const String _labelSeparator = ' · ';

enum EdgeLine { solid, dashed }

final class DiagramEdge {
  const DiagramEdge({
    required this.route,
    required this.label,
    required this.line,
  });

  final EdgeRoute route;
  final String? label;
  final EdgeLine line;
}

Offset findCurvePoint(EdgeCurve curve, double progress) {
  final double rest = 1 - progress;
  final double startWeight = rest * rest * rest;
  final double controlStartWeight = 3 * rest * rest * progress;
  final double controlEndWeight = 3 * rest * progress * progress;
  final double endWeight = progress * progress * progress;

  return curve.start * startWeight +
      curve.controlStart * controlStartWeight +
      curve.controlEnd * controlEndWeight +
      curve.end * endWeight;
}

String? describeConnectionLabel(AgentConnection connection) {
  final String? condition = connection.condition;
  final int? roundLimit = connection.roundLimit;
  if (roundLimit == null) {
    return condition;
  }

  final String limit = '$_roundLimitSymbol $roundLimit';
  if (condition == null) {
    return limit;
  }
  return '$condition$_labelSeparator$limit';
}

Offset findLabelCentre(EdgeRoute route) {
  switch (route) {
    case EdgeCurve():
      return findCurvePoint(route, _curveMiddle);
    case LoopRoute():
      return route.labelArea.center;
  }
}

LoopRoute _routeLoop({
  required CanvasPosition from,
  required CanvasPosition to,
  required Map<WorkflowAgentId, CanvasPosition> positions,
  required String? label,
}) {
  final Size labelSize = label == null ? Size.zero : measureEdgeLabel(label);

  return routeLoopEdge(
    source: findNodeRect(from),
    target: findNodeRect(to),
    nodes: <Rect>[
      for (final CanvasPosition position in positions.values)
        findNodeRect(position),
    ],
    labelSize: labelSize,
  );
}

DiagramEdge _describeEdge({
  required AgentConnection connection,
  required Map<WorkflowAgentId, CanvasPosition> positions,
  required EdgeLine line,
}) {
  final CanvasPosition? from = positions[connection.from];
  final CanvasPosition? to = positions[connection.to];
  if (from == null || to == null) {
    throw StateError('A connection points to an agent that is not drawn');
  }

  final String? label = describeConnectionLabel(connection);
  final EdgeRoute route = line == EdgeLine.dashed
      ? _routeLoop(from: from, to: to, positions: positions, label: label)
      : buildEdgeCurve(from: from, to: to);
  return DiagramEdge(route: route, label: label, line: line);
}

List<DiagramEdge> describeDiagramEdges({
  required List<WorkflowAgent> agents,
  required List<AgentConnection> connections,
}) {
  final Map<WorkflowAgentId, CanvasPosition> positions =
      <WorkflowAgentId, CanvasPosition>{
        for (final WorkflowAgent agent in agents) agent.id: agent.position,
      };
  return <DiagramEdge>[
    for (final AgentConnection connection in connections)
      _describeEdge(
        connection: connection,
        positions: positions,
        line: connection.isLoop ? EdgeLine.dashed : EdgeLine.solid,
      ),
  ];
}
