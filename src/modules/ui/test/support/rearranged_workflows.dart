import 'dart:math';

import 'package:agent_orchestration/shared/data/models/workflow.dart';

import 'changed_workflows.dart';

Workflow shuffleWorkflowSteps(Random random, Workflow workflow) {
  final List<WorkflowAgent> shuffled = List<WorkflowAgent>.of(workflow.agents);
  shuffled.shuffle(random);
  return workflow.withGraph(
    agents: shuffled,
    connections: workflow.connections,
  );
}
