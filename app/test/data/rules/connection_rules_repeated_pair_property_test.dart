import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/connection_rules.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/changed_workflows.dart';
import '../../support/picked_branching_connections.dart';
import '../../support/random_branching_workflows.dart';
import '../../support/random_inputs.dart';
import '../../support/random_workflows.dart';

const String _loopOutcome = 'again';
const int _loopRounds = 2;

Workflow _withConnection(Workflow workflow, AgentConnection connection) {
  return workflow.withGraph(
    agents: workflow.agents,
    connections: <AgentConnection>[...workflow.connections, connection],
  );
}

AgentConnection _randomCopy(Random random, AgentConnection original) {
  final String? condition = random.nextBool()
      ? null
      : pickOne(random, sampleOutcomes);
  return AgentConnection(
    from: original.from,
    to: original.to,
    condition: condition,
    roundLimit: random.nextBool() ? null : original.roundLimit,
  );
}

void main() {
  test(
    'test_describe_connections_problem_property_refuses_repeated_pairs',
    () {
      final Random random = seededRandom(77301);

      for (int i = 0; i < propertyIterations; i += 1) {
        final PickedBranchingConnection? picked =
            pickRandomBranchingConnection(random);
        if (picked == null) {
          continue;
        }
        final AgentConnection copy = _randomCopy(random, picked.connection);
        final Workflow repeated = _withConnection(picked.workflow, copy);

        final String? problem = describeConnectionsProblem(repeated);

        expect(describeConnectionsProblem(picked.workflow), isNull);
        expect(problem, isNotNull);
        final bool isPlainForwardCopy =
            copy.condition == null &&
            copy.roundLimit == null &&
            !picked.connection.isLoop;
        if (isPlainForwardCopy) {
          final String fromName = picked.workflow
              .findAgent(picked.connection.from)
              .name;
          final String toName = picked.workflow
              .findAgent(picked.connection.to)
              .name;
          expect(problem, contains('from $fromName to $toName'));
        }
      }
    },
  );

  test('test_describe_connections_problem_property_keeps_the_way_back', () {
    final Random random = seededRandom(77303);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomAcyclicWorkflow(random);
      if (workflow.connections.isEmpty) {
        continue;
      }
      final AgentConnection forward = pickOne(random, workflow.connections);
      final AgentConnection wayBack = AgentConnection(
        from: forward.to,
        to: forward.from,
        condition: _loopOutcome,
        roundLimit: 1 + random.nextInt(_loopRounds),
      );

      final String? problem = describeConnectionsProblem(
        _withConnection(workflow, wayBack),
      );

      expect(problem, isNull);
    }
  });
}
