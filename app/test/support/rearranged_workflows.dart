import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';

import 'changed_workflows.dart';
import 'random_workflows.dart';

Workflow moveEveryWorkflowStep(Random random, Workflow workflow) {
  final List<WorkflowAgent> moved = <WorkflowAgent>[
    for (final WorkflowAgent agent in workflow.agents)
      agent.copyWith(position: randomCanvasPosition(random)),
  ];
  return workflow.withGraph(agents: moved, connections: workflow.connections);
}

Workflow shuffleWorkflowSteps(Random random, Workflow workflow) {
  final List<WorkflowAgent> shuffled = List<WorkflowAgent>.of(workflow.agents);
  shuffled.shuffle(random);
  return workflow.withGraph(
    agents: shuffled,
    connections: workflow.connections,
  );
}
