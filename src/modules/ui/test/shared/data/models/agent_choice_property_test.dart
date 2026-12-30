import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/workflow_values.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/random_agent_choice_json.dart';
import '../../bridge/support/random_work_json.dart';

AgentChoice _copyChoice(AgentChoice choice) {
  return AgentChoice(
    agent: choice.agent,
    model: choice.model,
    effort: choice.effort,
  );
}

void main() {
  test('test_agent_choice_equality_property_follows_every_part', () {
    final Random random = seededRandom(91001);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentChoice first = randomAgentChoice(random);
      final AgentChoice second = randomAgentChoice(random);
      final bool hasSameParts =
          first.agent == second.agent &&
          first.model == second.model &&
          first.effort == second.effort;

      expect(first == second, hasSameParts);
      expect(_copyChoice(first), first);
      expect(_copyChoice(first).hashCode, first.hashCode);
    }
  });

  test('test_one_agent_doer_choice_property_keeps_every_part', () {
    final Random random = seededRandom(91002);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentChoice choice = randomAgentChoice(random);
      final OneAgentDoer doer = OneAgentDoer(
        choice.agent,
        model: choice.model,
        effort: choice.effort,
      );

      expect(doer.choice, choice);
      final bool isPlain = choice.model == null && choice.effort == null;
      expect(doer == OneAgentDoer(choice.agent), isPlain);
    }
  });

  test('test_copy_with_property_another_agent_drops_model_and_effort', () {
    final Random random = seededRandom(91004);
    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkflowAgent agent = decodeWorkflowAgent(
        randomWorkflowAgentJson(random),
      );
      final AgentChoice? choice = agent.choice;
      final AgentKind nextKind = pickOne(random, AgentKind.values);

      final WorkflowAgent changed = agent.copyWith(kind: nextKind);

      final bool keepsAgent = nextKind == choice?.agent;
      expect(changed.kind, nextKind);
      expect(changed.model, keepsAgent ? choice?.model : null);
      expect(changed.effort, keepsAgent ? choice?.effort : null);
      expect(agent.copyWith(name: 'renamed').choice, choice);
    }
  });
}
