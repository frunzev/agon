import 'dart:math';

import 'package:agent_orchestration/shared/data/node_backed.dart';

import '../../node_backed/support/simulated_node_replies.dart';
import '../../node_backed/support/simulated_person_step_node.dart';
import 'person_step_inputs.dart';

typedef AskedPersonStepNode = ({
  SimulatedPersonStepNode simulated,
  NodeBackedPersonStepRepository nodeBacked,
});

Future<AskedPersonStepNode> loadNodeAskingSteps(
  Random random, {
  required int askedCount,
}) async {
  final SimulatedPersonStepNode simulated = SimulatedPersonStepNode();
  for (int i = 0; i < askedCount; i += 1) {
    simulated.askFromElsewhere(random);
    simulated.openSteps.last['choices'] = randomStepChoices(random);
  }
  final NodeBackedPersonStepRepository nodeBacked =
      NodeBackedPersonStepRepository(
        channel: buildSimulatedChannel(simulated.answer),
      );
  await nodeBacked.load();
  return (simulated: simulated, nodeBacked: nodeBacked);
}
