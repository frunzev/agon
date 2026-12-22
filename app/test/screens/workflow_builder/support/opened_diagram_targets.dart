import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

import '../../../support/random_inputs.dart';
import 'editable_diagram_scene.dart';

typedef DiagramAtAgent = ({OpenDiagram open, ReachableAgent agent});

typedef DiagramAtEmptyPoint = ({OpenDiagram open, Offset empty});

typedef DiagramAtAgentAndEmptyPoint = ({
  OpenDiagram open,
  ReachableAgent agent,
  Offset empty,
});

Future<DiagramAtAgent?> openDiagramAtReachableAgent(
  WidgetTester tester,
  Random random, {
  required FindAgentPoint findPoint,
}) async {
  final OpenDiagram open = await openLaidOutDiagram(tester, random);
  final ReachableAgent? agent = pickReachableAgent(
    tester,
    random: random,
    workflow: open.workflow,
    findPoint: findPoint,
  );
  if (agent == null) {
    return null;
  }
  return (open: open, agent: agent);
}

Future<DiagramAtAgent?> openDiagramAtReachableStep(
  WidgetTester tester,
  Random random,
) {
  return openDiagramAtReachableAgent(
    tester,
    random,
    findPoint: findNodeCentre,
  );
}

Future<DiagramAtEmptyPoint?> openDiagramAtEmptyPoint(
  WidgetTester tester,
  Random random,
) async {
  final OpenDiagram open = await openLaidOutDiagram(tester, random);
  final Offset? empty = pickEmptyGlobalPoint(tester, random, open.workflow);
  if (empty == null) {
    return null;
  }
  return (open: open, empty: empty);
}

Future<DiagramAtAgentAndEmptyPoint?> openDiagramAtAgentAndEmptyPoint(
  WidgetTester tester,
  Random random, {
  required FindAgentPoint findPoint,
}) async {
  final DiagramAtAgent? target = await openDiagramAtReachableAgent(
    tester,
    random,
    findPoint: findPoint,
  );
  if (target == null) {
    return null;
  }
  final OpenDiagram open = target.open;
  final Offset? empty = pickEmptyGlobalPoint(tester, random, open.workflow);
  if (empty == null) {
    return null;
  }
  return (open: open, agent: target.agent, empty: empty);
}

typedef _DroppedConnection = ({
  AgentConnection drawn,
  WorkflowAgentId started,
  WorkflowAgentId dropped,
});

Future<_DroppedConnection?> _dragFromPortOntoStep(
  WidgetTester tester,
  Random random, {
  required FindAgentPoint findStartPort,
}) async {
  final DiagramAtAgent? target = await openDiagramAtReachableAgent(
    tester,
    random,
    findPoint: findStartPort,
  );
  if (target == null) {
    return null;
  }
  final ReachableAgent start = target.agent;
  final OpenDiagram open = target.open;
  final WorkflowAgent other = pickOne(random, open.workflow.agents);
  final Offset drop = findGlobalCanvasPoint(tester, findNodeCentre(other));
  final Offset away = start.global + randomDragShift(random);

  await dragThrough(tester, start.global, <Offset>[away, drop]);

  final AgentConnection drawn = open.scene.drawnConnections.single;
  expect(drawn.condition, isNull);
  expect(drawn.roundLimit, isNull);
  expect(open.scene.moves, isEmpty);
  return (drawn: drawn, started: start.agent.id, dropped: other.id);
}

Future<void> expectOutputDropConnectsIntoStep(
  WidgetTester tester,
  Random random,
) async {
  final _DroppedConnection? dropped = await _dragFromPortOntoStep(
    tester,
    random,
    findStartPort: findOutputPortOf,
  );
  if (dropped == null) {
    return;
  }
  expect(dropped.drawn.from, dropped.started);
  expect(dropped.drawn.to, dropped.dropped);
}

Future<void> expectInputDropConnectsFromStep(
  WidgetTester tester,
  Random random,
) async {
  final _DroppedConnection? dropped = await _dragFromPortOntoStep(
    tester,
    random,
    findStartPort: findInputPortOf,
  );
  if (dropped == null) {
    return;
  }
  expect(dropped.drawn.from, dropped.dropped);
  expect(dropped.drawn.to, dropped.started);
}
