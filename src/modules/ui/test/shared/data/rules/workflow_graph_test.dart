import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/workflow_graph.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/changed_workflows.dart';
import '../../../support/random_branching_workflows.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_workflows.dart';

void main() {
  test('test_order_agents_property_upstream_comes_first', () {
    final Random random = seededRandom(8101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomBranchingWorkflow(random);
      final List<WorkflowAgent> ordered = orderAgents(workflow);
      final List<WorkflowAgentId> orderedIds = <WorkflowAgentId>[
        for (final WorkflowAgent agent in ordered) agent.id,
      ];

      expect(orderedIds.toSet().length, workflow.agents.length);
      for (final AgentConnection connection in workflow.connections) {
        if (connection.isLoop) {
          continue;
        }
        expect(
          orderedIds.indexOf(connection.from),
          lessThan(orderedIds.indexOf(connection.to)),
        );
      }
    }
  });

  test('test_order_agents_property_unconnected_agents_follow_canvas', () {
    final Random random = seededRandom(8102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomAcyclicWorkflow(random)
          .withGraph(agents: randomAgents(random), connections: const []);
      final List<WorkflowAgent> ordered = orderAgents(workflow);

      for (int index = 1; index < ordered.length; index += 1) {
        final double previous = ordered[index - 1].position.vertical;
        expect(previous, lessThanOrEqualTo(ordered[index].position.vertical));
      }
    }
  });
}
