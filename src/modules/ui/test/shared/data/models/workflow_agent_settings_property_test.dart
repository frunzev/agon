import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../features/workflows/design_workflow/support/random_diagram_layouts.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_workflows.dart';
import '../../../support/workflow_agent_lookup.dart';

void main() {
  test('test_with_choice_property_changes_only_the_choice', () {
    final Random random = seededRandom(1230201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkflowAgent agent = randomAgent(random, 0);
      final AgentChoice choice = AgentChoice(
        agent: pickOne(random, AgentKind.values),
        model: random.nextBool() ? null : randomText(random),
        effort: random.nextBool() ? null : pickOne(random, AgentEffort.values),
      );

      final WorkflowAgent changed = agent.withChoice(choice);

      expect(changed.choice, choice);
      expect(changed.approvalPolicy, agent.approvalPolicy);
      if (agent.choice case final AgentChoice previous) {
        expect(changed.withChoice(previous), agent);
      }
    }
  });

  test('test_with_approval_policy_property_changes_only_the_policy', () {
    final Random random = seededRandom(1230202);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkflowAgent agent = randomAgent(random, 0);
      final ApprovalPolicy? policy = pickOne(random, <ApprovalPolicy?>[
        null,
        ...ApprovalPolicy.values,
      ]);

      final WorkflowAgent changed = agent.withApprovalPolicy(policy);

      expect(changed.approvalPolicy, policy);
      expect(changed.withApprovalPolicy(agent.approvalPolicy), agent);
    }
  });

  test('test_with_agent_property_replaces_only_that_step', () {
    final Random random = seededRandom(1230203);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomDiagramWorkflow(random);
      if (workflow.agents.isEmpty) {
        continue;
      }
      final WorkflowAgent chosen = pickOne(random, workflow.agents);
      final WorkflowAgent renamed = chosen.copyWith(
        name: '${chosen.name} renamed',
      );

      final Workflow changed = workflow.withAgent(renamed);

      expect(changed.findAgent(chosen.id), renamed);
      expect(changed.withAgent(chosen).agents, workflow.agents);
      expect(changed.connections, workflow.connections);
      expect(changed.signature, workflow.signature);
    }
  });
}
