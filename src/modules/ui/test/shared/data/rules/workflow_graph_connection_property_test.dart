import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/workflow_graph.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/changed_workflows.dart';
import '../../../support/random_branching_workflows.dart';
import '../../../support/random_inputs.dart';
import 'support/proposed_branching_connections.dart';

void main() {
  test('test_reaches_forward_property_every_step_reaches_itself', () {
    final Random random = seededRandom(52301);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomBranchingWorkflow(random);
      final WorkflowAgentId stranger = WorkflowAgentId('stranger-$i');

      for (final WorkflowAgent agent in workflow.agents) {
        expect(reachesForward(workflow, from: agent.id, to: agent.id), isTrue);
      }
      expect(reachesForward(workflow, from: stranger, to: stranger), isTrue);
    }
  });

  test('test_reaches_forward_property_loops_never_count', () {
    final Random random = seededRandom(52302);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow? workflow = randomNonEmptyBranchingWorkflow(random);
      if (workflow == null) {
        continue;
      }
      final Workflow forwardOnly = workflow.withGraph(
        agents: workflow.agents,
        connections: listForwardConnections(workflow),
      );
      final WorkflowAgentId from = pickOne(random, workflow.agents).id;
      final WorkflowAgentId to = pickOne(random, workflow.agents).id;

      expect(
        reachesForward(workflow, from: from, to: to),
        reachesForward(forwardOnly, from: from, to: to),
      );
    }
  });

  test('test_reaches_forward_property_is_transitive', () {
    final Random random = seededRandom(52303);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow? workflow = randomNonEmptyBranchingWorkflow(random);
      if (workflow == null) {
        continue;
      }
      final WorkflowAgentId first = pickOne(random, workflow.agents).id;
      final WorkflowAgentId middle = pickOne(random, workflow.agents).id;
      final WorkflowAgentId last = pickOne(random, workflow.agents).id;
      final bool isChained =
          reachesForward(workflow, from: first, to: middle) &&
          reachesForward(workflow, from: middle, to: last);

      if (isChained) {
        expect(reachesForward(workflow, from: first, to: last), isTrue);
      }
    }
  });
}
