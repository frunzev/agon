import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/naming.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';

import '../../support/random_inputs.dart';
import '../../support/workflow_graph_changes.dart';

const List<String> _ruleBreakingNames = <String>[
  '',
  'Plan',
  'write code',
  'run_tests',
  'café',
  'build, at most 3 rounds',
];

void main() {
  test('test_describe_signing_problem_property_signs_complete_workflows', () {
    final Random random = seededRandom(77321);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomCompleteWorkflow(random);
      if (workflow.agents.isEmpty) {
        continue;
      }

      final String? problem = describeSigningProblem(workflow);

      expect(problem, isNull);
    }
  });

  test('test_describe_signing_problem_property_refuses_repeated_pairs', () {
    final Random random = seededRandom(77322);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomCompleteWorkflow(random);
      if (workflow.connections.isEmpty) {
        continue;
      }
      final AgentConnection copied = pickOne(random, workflow.connections);
      final AgentConnection plainCopy = AgentConnection(
        from: copied.from,
        to: copied.to,
        condition: null,
        roundLimit: null,
      );

      final String? problem = describeSigningProblem(
        appendConnection(workflow, plainCopy),
      );

      expect(problem, isNotNull);
    }
  });

  test('test_describe_signing_problem_property_refuses_bad_step_names', () {
    final Random random = seededRandom(77323);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomCompleteWorkflow(random);
      if (workflow.agents.isEmpty) {
        continue;
      }
      final String name = pickOne(random, _ruleBreakingNames);
      final Workflow badlyNamed = renameRandomStep(random, workflow, name);

      final String? problem = describeSigningProblem(badlyNamed);

      final String nameProblem = describeNameProblem(name) ?? '';
      expect(nameProblem, isNotEmpty);
      expect(problem, contains(nameProblem));
    }
  });
}
