import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/workflow_graph.dart';

import '../../../support/random_branching_workflows.dart';
import 'connection_proposals.dart';

typedef ProposedConnection = ({Workflow workflow, AgentConnection proposal});

typedef AllowedConnection = ({
  Workflow workflow,
  AgentConnection proposal,
  Workflow connected,
});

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

AllowedConnection? connectRandomAllowedConnection(Random random) {
  final ProposedConnection? proposed = proposeRandomBranchingConnection(
    random,
  );
  if (proposed == null) {
    return null;
  }
  if (isConnectionRefused(proposed.workflow, proposed.proposal)) {
    return null;
  }
  final Workflow connected = connectAgents(
    proposed.workflow,
    proposed.proposal,
  );
  return (
    workflow: proposed.workflow,
    proposal: proposed.proposal,
    connected: connected,
  );
}
