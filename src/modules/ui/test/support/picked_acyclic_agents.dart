import 'dart:math';

import 'package:agent_orchestration/shared/data/models/workflow.dart';

import 'random_inputs.dart';
import 'random_workflows.dart';

typedef PickedWorkflowAgent = ({Workflow workflow, WorkflowAgent agent});

PickedWorkflowAgent? pickRandomAcyclicAgent(Random random) {
  final Workflow workflow = randomAcyclicWorkflow(random);
  if (workflow.agents.isEmpty) {
    return null;
  }
  final WorkflowAgent agent = pickOne(random, workflow.agents);
  return (workflow: workflow, agent: agent);
}
