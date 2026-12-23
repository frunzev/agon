import 'dart:math';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/workflow_graph.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/changed_workflows.dart';
import '../../support/random_branching_workflows.dart';
import '../../support/random_inputs.dart';
import 'support/connection_proposals.dart';
import 'support/proposed_branching_connections.dart';

typedef _ConnectionJudge<Judgement> = Judgement Function(
  Workflow workflow,
  AgentConnection connection,
);

void _expectJudgementIgnoresConditionAndRounds<Judgement>({
  required int seed,
  required _ConnectionJudge<Judgement> judge,
}) {
  final Random random = seededRandom(seed);

  for (int i = 0; i < propertyIterations; i += 1) {
    final ProposedConnection? proposed = proposeRandomBranchingConnection(
      random,
    );
    if (proposed == null) {
      continue;
    }
    final AgentConnection plain = proposeConnection(
      proposed.proposal.from,
      proposed.proposal.to,
      roundLimit: null,
    );

    expect(
      judge(proposed.workflow, proposed.proposal),
      judge(proposed.workflow, plain),
    );
  }
}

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

  test('test_points_back_property_reversed_forward_edges_point_back', () {
    final Random random = seededRandom(52304);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomBranchingWorkflow(random);

      for (final AgentConnection edge in listForwardConnections(workflow)) {
        final AgentConnection reversed = proposeConnection(
          edge.to,
          edge.from,
          roundLimit: random.nextBool() ? null : 3,
        );

        expect(pointsBack(workflow, reversed), isTrue);
        expect(pointsBack(workflow, edge), isFalse);
      }
    }
  });

  test('test_points_back_property_ignores_condition_and_rounds', () {
    _expectJudgementIgnoresConditionAndRounds(seed: 52305, judge: pointsBack);
  });
}
