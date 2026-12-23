import 'dart:math';

import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/random_workflows.dart';
import '../../support/unknown_device_names.dart';
import 'support/random_diagram_layouts.dart';
import 'support/random_node_fields.dart';

const String _designPersonKind = 'You';
const String _designPersonTarget = 'Waits for your answer';
const String _designNotSetUp = 'Not set up';

final DeviceNames _noDeviceNames = DeviceNames(const <Device>[]);

DiagramNode _describe(WorkflowAgent agent, DeviceNames deviceNames) {
  return describeAgentNode(agent: agent, deviceNames: deviceNames);
}

void main() {
  test('test_diagram_node_new_property_keeps_every_field', () {
    final Random random = seededRandom(119201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CanvasPosition position = randomCanvasPosition(random);
      final (
        :String kindText,
        :String name,
        :String? targetText,
        :StepKind stepKind,
      ) = randomNodeFields(
        random,
      );

      final DiagramNode node = DiagramNode(
        position: position,
        kindText: kindText,
        name: name,
        targetText: targetText,
        stepKind: stepKind,
      );

      expect(node.position, same(position));
      expect(node.kindText.codeUnits, kindText.codeUnits);
      expect(node.name.codeUnits, name.codeUnits);
      expect(node.targetText, targetText);
      expect(node.stepKind, stepKind);
    }
  });

  test('test_describe_node_target_property_people_wait_for_an_answer', () {
    final Random random = seededRandom(119205);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomValidWorkflow(random);
      final DeviceNames deviceNames = randomKnownDeviceNames(random)
          .deviceNames;

      for (final WorkflowAgent agent in workflow.agents) {
        if (agent.stepKind != StepKind.person) {
          continue;
        }
        final DiagramNode node = _describe(agent, deviceNames);

        expect(node.targetText, _designPersonTarget);
      }
    }
  });

  test('test_describe_node_target_property_agents_name_their_runner', () {
    final Random random = seededRandom(119206);

    for (int i = 0; i < propertyIterations; i += 1) {
      final KnownDeviceNames known = randomKnownDeviceNames(random);
      final WorkflowAgent agent = randomAgent(
        random,
        0,
      ).copyWith(runsOn: SpecificRunner(known.device.id));

      final DiagramNode node = _describe(agent, known.deviceNames);

      expect(node.targetText, known.device.name);
    }
  });

  test('test_describe_node_target_property_is_never_blank', () {
    final Random random = seededRandom(119207);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomValidWorkflow(random);
      final UnknownDeviceNames unknown = randomUnknownDeviceNames(random);

      for (final WorkflowAgent agent in workflow.agents) {
        final DiagramNode node = _describe(agent, unknown.withoutDevice);

        expect(node.targetText, isNotNull);
        expect(node.targetText!.trim(), isNotEmpty);
      }
    }
  });

  test('test_describe_node_kind_property_people_say_you', () {
    final Random random = seededRandom(119208);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomValidWorkflow(random);

      for (final WorkflowAgent agent in workflow.agents) {
        final DiagramNode node = _describe(agent, _noDeviceNames);
        final String expected = switch (agent.stepKind) {
          StepKind.person => _designPersonKind,
          StepKind.agent => agent.kind?.label ?? _designNotSetUp,
        };

        expect(node.kindText, expected);
      }
    }
  });
}
