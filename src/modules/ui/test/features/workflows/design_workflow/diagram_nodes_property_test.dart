import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_nodes.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/presentation/agent_choice_text.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/runner_target_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_agent_catalog.dart';
import '../../../support/gallery/gallery_devices.dart';
import '../../../support/random_inputs.dart';
import '../../../support/unknown_device_names.dart';
import 'support/random_diagram_layouts.dart';

const String _designPersonKind = 'You';
const String _designPersonTarget = 'Waits for your answer';

DiagramNode _describe({
  required WorkflowAgent agent,
  required DeviceNames deviceNames,
  required WorkflowAgentId? selectedStepId,
  WorkflowAgentId? addingStepId,
}) {
  return describeAgentNode(
    agent: agent,
    deviceNames: deviceNames,
    catalog: galleryAgentCatalog,
    selectedStepId: selectedStepId,
    addingStepId: addingStepId,
  );
}

void main() {
  test('test_describe_agent_node_property_people_wait_for_an_answer', () {
    final Random random = seededRandom(119205);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomValidWorkflow(random);
      final DeviceNames deviceNames = randomKnownDeviceNames(random)
          .deviceNames;

      for (final WorkflowAgent agent in workflow.agents) {
        final DiagramNode node = _describe(
          agent: agent,
          deviceNames: deviceNames,
          selectedStepId: null,
        );
        final bool isPerson = agent.stepKind == StepKind.person;

        expect(node.targetText == _designPersonTarget, isPerson);
        expect(node.kindText == _designPersonKind, isPerson);
        expect(node.agent, isPerson ? null : agent.kind);
      }
    }
  });

  test('test_describe_agent_node_property_agents_show_choice_and_runner', () {
    final Random random = seededRandom(119206);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomValidWorkflow(random);
      final DeviceNames deviceNames = randomKnownDeviceNames(random)
          .deviceNames;

      for (final WorkflowAgent agent in workflow.agents) {
        if (agent.stepKind == StepKind.person) {
          continue;
        }
        final DiagramNode node = _describe(
          agent: agent,
          deviceNames: deviceNames,
          selectedStepId: null,
        );

        expect(
          node.kindText,
          describeAgentChoice(
            choice: agent.choice,
            catalog: galleryAgentCatalog,
          ),
        );
        expect(
          node.targetText,
          describeRunnerTargetText(agent.runsOn, deviceNames),
        );
      }
    }
  });

  test('test_describe_agent_node_property_only_the_chosen_step_is_marked', () {
    final Random random = seededRandom(119303);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomDiagramWorkflow(random);
      if (workflow.agents.isEmpty) {
        continue;
      }
      final WorkflowAgentId chosen = pickOne(random, workflow.agents).id;

      for (final WorkflowAgent agent in workflow.agents) {
        final DiagramNode node = _describe(
          agent: agent,
          deviceNames: DeviceNames(galleryDevices),
          selectedStepId: chosen,
        );

        expect(node.isSelected, agent.id == chosen);
        expect(node.stepId, agent.id);
        expect(node.position, same(agent.position));
        expect(node.name, agent.name);
      }
    }
  });

  test('test_describe_agent_node_property_only_the_new_step_is_marked', () {
    final Random random = seededRandom(119305);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomValidWorkflow(random);
      if (workflow.agents.isEmpty) {
        continue;
      }
      final WorkflowAgentId adding = pickOne(random, workflow.agents).id;

      for (final WorkflowAgent agent in workflow.agents) {
        final DiagramNode node = _describe(
          agent: agent,
          deviceNames: DeviceNames(galleryDevices),
          selectedStepId: null,
          addingStepId: adding,
        );

        expect(node.isBeingAdded, agent.id == adding);
        expect(node.targetText == addingStepText, agent.id == adding);
      }
    }
  });

  test('test_spread_wide_steps_property_boxes_in_design_columns_never_'
      'touch', () {
    final Random random = seededRandom(119304);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<WorkflowAgent> steps = <WorkflowAgent>[
        for (final WorkflowAgent drawn in randomLaidOutWorkflow(random).agents)
          drawn.copyWith(
            position: CanvasPosition(
              horizontal: drawn.position.horizontal / 2,
              vertical: drawn.position.vertical,
            ),
          ),
      ];
      final List<WorkflowAgent> spread = spreadWideSteps(steps);

      for (int j = 0; j < steps.length; j += 1) {
        expect(spread[j].id, steps[j].id);
        expect(spread[j].position.vertical, steps[j].position.vertical);
        for (int k = 0; k < j; k += 1) {
          expect(
            findNodeRect(
              spread[j].position,
              nodeHeight: CanvasMetrics.nodeHeight,
            ).overlaps(
              findNodeRect(
                spread[k].position,
                nodeHeight: CanvasMetrics.nodeHeight,
              ),
            ),
            isFalse,
          );
        }
      }
    }
  });
}
