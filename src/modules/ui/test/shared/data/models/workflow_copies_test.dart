import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_workflows.dart';

void main() {
  test('test_copy_with_property_untouched_fields_kept', () {
    final Random random = seededRandom(9401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkflowAgent agent = randomAgent(random, i);
      final String task = randomText(random);
      final WorkflowAgent copy = agent.copyWith(task: task);

      expect(copy.id, agent.id);
      expect(copy.name, agent.name);
      expect(copy.kind, agent.kind);
      expect(copy.task, task);
      expect(copy.runsOn, agent.runsOn);
      expect(copy.skills, agent.skills);
      expect(copy.usesAutomaticSkills, agent.usesAutomaticSkills);
      expect(copy.approvalPolicy, agent.approvalPolicy);
      expect(copy.position, same(agent.position));
    }
  });

  test('test_canvas_position_equals_property_only_same_offsets_match', () {
    final Random random = seededRandom(9411);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CanvasPosition position = randomCanvasPosition(random);
      final CanvasPosition copy = copyPosition(position);
      final CanvasPosition lowered = CanvasPosition(
        horizontal: position.horizontal,
        vertical: position.vertical + 1,
      );

      expect(copy, position);
      expect(copy.hashCode, position.hashCode);
      expect(lowered, isNot(position));
    }
  });

  test('test_workflow_agent_equals_property_only_same_fields_match', () {
    final Random random = seededRandom(9412);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkflowAgent agent = randomAgent(random, i);
      final WorkflowAgent copy = agent.copyWith(
        skills: List<SkillId>.of(agent.skills),
        position: copyPosition(agent.position),
      );
      final WorkflowAgent retasked = agent.copyWith(
        task: '${agent.task} again',
      );

      expect(copy, agent);
      expect(copy.hashCode, agent.hashCode);
      expect(retasked, isNot(agent));
    }
  });

  test('test_agent_connection_equality_property_same_ends_equal', () {
    final Random random = seededRandom(9403);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkflowAgentId from = WorkflowAgentId('a${random.nextInt(4)}');
      final WorkflowAgentId to = WorkflowAgentId('a${random.nextInt(4)}');
      final AgentConnection first = AgentConnection(
        from: from,
        to: to,
        condition: null,
        roundLimit: null,
      );
      final AgentConnection second = AgentConnection(
        from: from,
        to: to,
        condition: null,
        roundLimit: null,
      );
      final AgentConnection reversed = AgentConnection(
        from: to,
        to: from,
        condition: null,
        roundLimit: null,
      );

      expect(first, second);
      expect(first.hashCode, second.hashCode);
      expect(first == reversed, from == to);
    }
  });
}
