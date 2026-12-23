import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';

import '../../../support/random_branching_workflows.dart';
import 'connection_proposals.dart';

typedef ProposedConnection = ({Workflow workflow, AgentConnection proposal});

Workflow? randomNonEmptyBranchingWorkflow(Random random) {
  final Workflow workflow = randomBranchingWorkflow(random);
  if (workflow.agents.isEmpty) {
    return null;
  }
  return workflow;
}

ProposedConnection? proposeRandomBranchingConnection(Random random) {
  final Workflow? workflow = randomNonEmptyBranchingWorkflow(random);
  if (workflow == null) {
    return null;
  }
  final AgentConnection proposal = randomConnectionProposal(random, workflow);
  return (workflow: workflow, proposal: proposal);
}
