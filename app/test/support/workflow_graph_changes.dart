import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';

import 'changed_workflows.dart';
import 'random_inputs.dart';

Workflow appendConnection(Workflow workflow, AgentConnection connection) {
  return workflow.withGraph(
    agents: workflow.agents,
    connections: <AgentConnection>[...workflow.connections, connection],
  );
}

Workflow insertConnectionAtRandom(
  Random random,
  Workflow workflow,
  AgentConnection added,
) {
  final List<AgentConnection> connections = List<AgentConnection>.of(
    workflow.connections,
  );
  connections.insert(random.nextInt(connections.length + 1), added);
  return workflow.withGraph(agents: workflow.agents, connections: connections);
}

Workflow renameRandomStep(Random random, Workflow workflow, String name) {
  final WorkflowAgent renamed = pickOne(random, workflow.agents);
  return workflow.withGraph(
    agents: <WorkflowAgent>[
      for (final WorkflowAgent agent in workflow.agents)
        if (agent.id == renamed.id) agent.copyWith(name: name) else agent,
    ],
    connections: workflow.connections,
  );
}
