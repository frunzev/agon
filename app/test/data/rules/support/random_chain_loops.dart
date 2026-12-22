import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';

import 'random_connection_chains.dart';

typedef ChainWithOrderedPair = ({
  List<WorkflowAgent> agents,
  WorkflowAgent earlier,
  WorkflowAgent later,
});

ChainWithOrderedPair randomChainWithOrderedPair(Random random) {
  final List<WorkflowAgent> agents = randomChainAgents(random);
  final OrderedAgentPair pair = pickOrderedPair(random, agents);
  return (agents: agents, earlier: pair.earlier, later: pair.later);
}

AgentConnection buildBackLoop(
  ChainWithOrderedPair chain, {
  required String? condition,
  required int? roundLimit,
}) {
  return buildConnection(
    chain.later,
    chain.earlier,
    condition: condition,
    roundLimit: roundLimit,
  );
}

String? describeChainWithBackLoop(
  ChainWithOrderedPair chain, {
  required String? condition,
  required int? roundLimit,
}) {
  final AgentConnection backLoop = buildBackLoop(
    chain,
    condition: condition,
    roundLimit: roundLimit,
  );
  return describeChainWith(chain.agents, <AgentConnection>[backLoop]);
}

String describeBackLoopEnds(ChainWithOrderedPair chain) {
  return describeConnectionEnds(chain.later, chain.earlier);
}
