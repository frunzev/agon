import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/gallery/gallery_devices.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/workflow_builder/builder_selection.dart';
import 'package:agent_orchestration/screens/workflow_builder/editable_workflow_diagram.dart';
import 'package:agent_orchestration/screens/workflow_builder/selectable_workflow_diagram.dart';

import '../../support/random_inputs.dart';
import '../../support/random_workflows.dart';
import '../../support/widget_harness.dart';

const Size _diagramSize = Size(desktopWidth, desktopHeight);
const int _largestRoundLimit = 9;

final class _DiagramReports {
  final List<BuilderSelection?> selections = <BuilderSelection?>[];
  final List<WorkflowAgentId> movedAgents = <WorkflowAgentId>[];
  final List<AgentConnection> connections = <AgentConnection>[];

  void recordMove(WorkflowAgentId agentId, CanvasPosition _) {
    movedAgents.add(agentId);
  }
}

Workflow _randomWorkflowWithAgents(Random random) {
  Workflow workflow = randomAcyclicWorkflow(random);
  while (workflow.agents.isEmpty) {
    workflow = randomAcyclicWorkflow(random);
  }
  return workflow;
}

AgentConnection _randomConnection(Random random, Workflow workflow) {
  return AgentConnection(
    from: pickOne(random, workflow.agents).id,
    to: pickOne(random, workflow.agents).id,
    condition: random.nextBool() ? null : randomText(random),
    roundLimit: random.nextBool() ? null : random.nextInt(_largestRoundLimit),
  );
}

typedef _OpenDiagram = ({
  Workflow workflow,
  _DiagramReports reports,
  EditableWorkflowDiagram inner,
});

Future<_OpenDiagram> _openRandomDiagram(
  WidgetTester tester,
  Random random,
) async {
  final Workflow workflow = _randomWorkflowWithAgents(random);
  final _DiagramReports reports = _DiagramReports();
  useViewSize(tester, _diagramSize);
  await tester.pumpWidget(
    wrapInApp(
      SelectableWorkflowDiagram(
        workflow: workflow,
        selection: null,
        deviceNames: DeviceNames(galleryDevices),
        onSelected: reports.selections.add,
        onAgentMoved: reports.recordMove,
        onAgentsConnected: reports.connections.add,
      ),
      platform: desktopPlatform,
    ),
  );

  final EditableWorkflowDiagram inner = tester.widget<EditableWorkflowDiagram>(
    find.byType(EditableWorkflowDiagram),
  );
  return (workflow: workflow, reports: reports, inner: inner);
}

void main() {
  testWidgets('test_build_property_hands_the_workflow_and_owner_callbacks_'
      'to_the_editable_diagram', (WidgetTester tester) async {
    final Random random = seededRandom(1192701);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenDiagram opened = await _openRandomDiagram(tester, random);
      final WorkflowAgent agent = pickOne(random, opened.workflow.agents);
      final AgentConnection connection = _randomConnection(
        random,
        opened.workflow,
      );

      opened.inner.onAgentMoved(agent.id, agent.position);
      opened.inner.onAgentsConnected(connection);

      expect(opened.inner.workflow, same(opened.workflow));
      expect(opened.inner.selection, isNull);
      expect(opened.reports.movedAgents, <WorkflowAgentId>[agent.id]);
      expect(opened.reports.connections, <AgentConnection>[connection]);
      expect(opened.reports.selections, isEmpty);
    }
  });

  testWidgets('test_select_step_property_reports_the_step_as_selected', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1192702);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenDiagram opened = await _openRandomDiagram(tester, random);
      final WorkflowAgentId agentId = pickOne(
        random,
        opened.workflow.agents,
      ).id;

      opened.inner.onAgentSelected(agentId);

      final BuilderSelection? reported = opened.reports.selections.single;
      expect(findSelectedStepId(reported), agentId);
    }
  });

  testWidgets('test_select_connection_property_reports_the_connection_as_'
      'selected', (WidgetTester tester) async {
    final Random random = seededRandom(1192703);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenDiagram opened = await _openRandomDiagram(tester, random);
      final AgentConnection connection = _randomConnection(
        random,
        opened.workflow,
      );

      opened.inner.onConnectionSelected(connection);

      final BuilderSelection? reported = opened.reports.selections.single;
      expect(findSelectedConnection(reported), same(connection));
    }
  });

  testWidgets('test_clear_selection_property_reports_no_selection', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1192704);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenDiagram opened = await _openRandomDiagram(tester, random);
      final int clearCount = 1 + random.nextInt(3);

      for (int clear = 0; clear < clearCount; clear += 1) {
        opened.inner.onSelectionCleared();
      }

      expect(
        opened.reports.selections,
        List<BuilderSelection?>.filled(clearCount, null),
      );
    }
  });
}
