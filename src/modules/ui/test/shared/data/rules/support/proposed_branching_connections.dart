import 'dart:math';

import 'package:agent_orchestration/shared/data/models/workflow.dart';

import '../../../../support/random_branching_workflows.dart';

Workflow? randomNonEmptyBranchingWorkflow(Random random) {
  final Workflow workflow = randomBranchingWorkflow(random);
  if (workflow.agents.isEmpty) {
    return null;
  }
  return workflow;
}
