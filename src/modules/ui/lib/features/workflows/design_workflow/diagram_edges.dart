import 'dart:ui';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/edge_label.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/loop_route.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';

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

DiagramEdge _describeEdge({
  required AgentConnection connection,
  required Map<WorkflowAgentId, Rect> nodes,
  required EdgeLine line,
}) {
  final Rect? source = nodes[connection.from];
  final Rect? target = nodes[connection.to];
  if (source == null || target == null) {
    throw StateError('A connection points to an agent that is not drawn');
  }

  final String? label = describeConnectionLabel(connection);
  final EdgeRoute route = line == EdgeLine.dashed
      ? routeLoopEdge(
          source: source,
          target: target,
          nodes: nodes.values.toList(),
          labelSize: label == null ? Size.zero : measureEdgeLabel(label),
        )
      : connectPoints(start: source.bottomCenter, end: target.topCenter);
  return DiagramEdge(route: route, label: label, line: line);
}

List<DiagramEdge> describeDiagramEdges({
  required List<WorkflowAgent> agents,
  required List<AgentConnection> connections,
  required double nodeHeight,
}) {
  final Map<WorkflowAgentId, Rect> nodes = <WorkflowAgentId, Rect>{
    for (final WorkflowAgent agent in agents)
      agent.id: findNodeRect(agent.position, nodeHeight: nodeHeight),
  };
  return <DiagramEdge>[
    for (final AgentConnection connection in connections)
      _describeEdge(
        connection: connection,
        nodes: nodes,
        line: connection.isLoop ? EdgeLine.dashed : EdgeLine.solid,
      ),
  ];
}
