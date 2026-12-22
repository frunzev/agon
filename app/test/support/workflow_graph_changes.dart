import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';

import 'random_branching_workflows.dart';
import 'random_inputs.dart';

const String completeAgentTask = 'Do the work';

Workflow randomCompleteWorkflow(Random random) {
  final Workflow workflow = randomBranchingWorkflow(random);
  return workflow.withGraph(
    agents: <WorkflowAgent>[
      for (final WorkflowAgent agent in workflow.agents)
        agent.copyWith(
          kind: agent.kind ?? pickOne(random, AgentKind.values),
          task: completeAgentTask,
        ),
    ],
    connections: workflow.connections,
  );
}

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
