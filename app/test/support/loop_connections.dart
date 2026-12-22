import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';

import 'picked_branching_connections.dart';
import 'random_branching_workflows.dart';
import 'random_inputs.dart';

List<AgentConnection> listLoopConnections(Workflow workflow) {
  return <AgentConnection>[
    for (final AgentConnection connection in workflow.connections)
      if (connection.isLoop) connection,
  ];
}

PickedBranchingConnection? pickRandomLoopConnection(Random random) {
  final Workflow workflow = randomBranchingWorkflow(random);
  final List<AgentConnection> loops = listLoopConnections(workflow);
  if (loops.isEmpty) {
    return null;
  }
  final AgentConnection loop = pickOne(random, loops);
  return (workflow: workflow, connection: loop);
}
