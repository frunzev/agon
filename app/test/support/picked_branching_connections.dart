import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';

import 'random_branching_workflows.dart';
import 'random_inputs.dart';

typedef PickedBranchingConnection = ({
  Workflow workflow,
  AgentConnection connection,
});

PickedBranchingConnection? pickRandomBranchingConnection(Random random) {
  final Workflow workflow = randomBranchingWorkflow(random);
  if (workflow.connections.isEmpty) {
    return null;
  }
  final AgentConnection connection = pickOne(random, workflow.connections);
  return (workflow: workflow, connection: connection);
}
