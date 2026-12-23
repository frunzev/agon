import 'dart:math';

import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../bridge/support/hostile_texts.dart';
import '../../support/changed_workflows.dart';
import '../../support/random_inputs.dart';
import '../../support/random_workflows.dart';
import 'support/random_diagram_layouts.dart';

const String _designNotSetUp = 'Not set up';

final DeviceNames _noDeviceNames = DeviceNames(const <Device>[]);

DiagramNode _describe(WorkflowAgent agent, Workflow workflow) {
  return describeAgentNode(agent: agent, deviceNames: _noDeviceNames);
}

Workflow _removeConnections(Workflow workflow) {
  return workflow.withGraph(
    agents: workflow.agents,
    connections: const <AgentConnection>[],
  );
}

void main() {
  test('test_describe_node_kind_property_agents_show_their_kind', () {
    final Random random = seededRandom(119301);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkflowAgent agent = randomAgent(random, 0);
      final AgentKind? kind = agent.kind;
      final Workflow lone = randomValidWorkflow(random).withGraph(
        agents: <WorkflowAgent>[agent],
        connections: const <AgentConnection>[],
      );
      final String kindText = _describe(agent, lone).kindText;

      expect(kindText, kind == null ? _designNotSetUp : kind.label);
    }
  });

  test('test_describe_node_kind_property_ignores_links_and_look', () {
    final Random random = seededRandom(119302);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomValidWorkflow(random);
      final Workflow bare = _removeConnections(workflow);

      for (final WorkflowAgent agent in workflow.agents) {
        expect(
          _describe(agent, bare).kindText,
          _describe(agent, workflow).kindText,
        );
      }
    }
  });

  test('test_describe_agent_node_property_keeps_the_step_identity', () {
    final Random random = seededRandom(119303);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomDiagramWorkflow(random);

      for (final WorkflowAgent agent in workflow.agents) {
        final DiagramNode node = _describe(agent, workflow);

        expect(node.position, same(agent.position));
        expect(node.name, agent.name);
        expect(node.stepKind, agent.stepKind);
      }
    }
  });

  test('test_diagram_node_new_property_keeps_a_missing_target', () {
    final Random random = seededRandom(119307);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DiagramNode node = DiagramNode(
        position: randomCanvasPosition(random),
        kindText: randomText(random),
        name: randomText(random),
        targetText: null,
        stepKind: pickOne(random, StepKind.values),
      );

      expect(node.targetText, isNull);
    }
  });

  test('test_diagram_node_new_property_fields_do_not_leak', () {
    final Random random = seededRandom(119308);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String kindText = randomHostileText(random);
      final String name = randomHostileText(random);
      final DiagramNode node = DiagramNode(
        position: randomCanvasPosition(random),
        kindText: kindText,
        name: name,
        targetText: name,
        stepKind: pickOne(random, StepKind.values),
      );

      expect(node.kindText, kindText);
      expect(node.name, name);
      expect(node.targetText, name);
    }
  });
}
