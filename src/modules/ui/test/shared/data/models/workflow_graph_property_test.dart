import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';

import '../../../support/changed_workflows.dart';
import '../../../support/random_workflows.dart';
import '../../../support/sample_scopes.dart';
import '../../bridge/support/hostile_texts.dart';
import '../../bridge/support/list_copy_properties.dart';
import '../../bridge/support/node_json_primitives.dart';
import '../../bridge/support/random_moments.dart';
import '../../bridge/support/random_typed_values.dart';
import 'support/domain_model_properties.dart';

const int _agentIndexSpan = 9;

WorkflowSignature? _randomOptionalSignature(Random random) {
  if (random.nextBool()) {
    return null;
  }
  return WorkflowSignature(
    signedBy: randomDeviceId(random),
    signature: randomBytes(random),
    signedDocument: randomHostileText(random),
    signedAt: randomPreciseMoment(random),
  );
}

ModelFieldValues _randomWorkflowFields(Random random) {
  final Workflow graph = randomAcyclicWorkflow(random);

  return <Object?>[
    randomWorkflowId(random),
    randomHostileText(random),
    randomWorkspaceScope(random),
    graph.agents,
    graph.connections,
    _randomOptionalSignature(random),
  ];
}

Workflow _buildWorkflow(ModelFieldValues fieldValues) {
  return Workflow(
    id: fieldValues[0]! as WorkflowId,
    name: fieldValues[1]! as String,
    availability: fieldValues[2]! as WorkspaceScope,
    agents: fieldValues[3]! as List<WorkflowAgent>,
    connections: fieldValues[4]! as List<AgentConnection>,
    signature: fieldValues[5] as WorkflowSignature?,
  );
}

ModelFieldValues _readWorkflowFields(Workflow workflow) {
  return <Object?>[
    workflow.id,
    workflow.name,
    workflow.availability,
    workflow.agents,
    workflow.connections,
    workflow.signature,
  ];
}

Workflow _randomWorkflow(Random random) {
  return _buildWorkflow(_randomWorkflowFields(random));
}

Workflow _buildWorkflowWithAgents(Random random, List<WorkflowAgent> agents) {
  return _randomWorkflow(random)
      .withGraph(agents: agents, connections: const <AgentConnection>[]);
}

Workflow _buildWorkflowWithConnections(
  Random random,
  List<AgentConnection> connections,
) {
  return _randomWorkflow(random)
      .withGraph(agents: const <WorkflowAgent>[], connections: connections);
}

AgentConnection _randomConnection(Random random) {
  return AgentConnection(
    from: WorkflowAgentId(randomHostileText(random)),
    to: WorkflowAgentId(randomHostileText(random)),
    condition: null,
    roundLimit: null,
  );
}

void main() {
  testModelConstructorProperties(
    const ModelConstructor<Workflow>(
      testNamePrefix: 'test_workflow_constructor_property',
      seed: 703901,
      randomFieldValues: _randomWorkflowFields,
      construct: _buildWorkflow,
      readFieldValues: _readWorkflowFields,
    ),
  );

  testListCopyProperties(
    ListCopy<Workflow, WorkflowAgent>(
      testNamePrefix: 'test_workflow_constructor_property_agents',
      seed: 703911,
      buildElement: (Random random) =>
          randomAgent(random, random.nextInt(_agentIndexSpan)),
      construct: _buildWorkflowWithAgents,
      readList: (Workflow workflow) => workflow.agents,
    ),
  );

  testListCopyProperties(
    ListCopy<Workflow, AgentConnection>(
      testNamePrefix: 'test_workflow_constructor_property_connections',
      seed: 703921,
      buildElement: _randomConnection,
      construct: _buildWorkflowWithConnections,
      readList: (Workflow workflow) => workflow.connections,
    ),
  );
}
