import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/workflow_graph.dart';

bool _isAcyclic(Workflow workflow) {
  final List<WorkflowAgent> ordered = orderAgents(workflow);
  final List<WorkflowAgentId> ids = <WorkflowAgentId>[
    for (final WorkflowAgent agent in ordered) agent.id,
  ];

  for (final AgentConnection connection in workflow.connections) {
    if (ids.indexOf(connection.from) >= ids.indexOf(connection.to)) {
      return false;
    }
  }
  return true;
}

void expectSoundWorkflows(FakeWorkflowRepository repository) {
  final List<Workflow> workflows = repository.listWorkflows();
  final Set<WorkflowId> ids = <WorkflowId>{
    for (final Workflow workflow in workflows) workflow.id,
  };
  expect(ids.length, workflows.length);

  for (final Workflow workflow in workflows) {
    final Set<String> names = <String>{
      for (final WorkflowAgent agent in workflow.agents) agent.name,
    };
    expect(names.length, workflow.agents.length);
    expect(_isAcyclic(workflow), isTrue);
  }
}
