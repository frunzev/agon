import 'dart:math';

import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../fakes/support/unsaved_workflows.dart';
import '../fakes/support/workspace_inputs.dart';
import 'support/node_backed_harness.dart'
    show buildSingleWorkspaceRepository, harnessWorkspaceId;
import 'support/simulated_node_replies.dart';
import 'support/simulated_workflow_node.dart';
import 'support/simulated_workflow_views.dart';

final class _CreatingNode {
  final List<SimulatedCommand> createCommands = <SimulatedCommand>[];

  late final NodeCommandChannel channel = buildSimulatedChannel(_answer);

  String _answer(String inputJson) {
    return answerSimulatedCommand(
      inputJson: inputJson,
      handlers: <String, SimulatedHandler>{
        'list_workflows': (SimulatedCommand command) => <Object?>[],
        'create_workflow': _createWorkflow,
      },
      failingCommands: const <String>{},
    );
  }

  Object? _createWorkflow(SimulatedCommand command) {
    createCommands.add(command);
    final Map<String, Object?> workflow = <String, Object?>{
      'id': 'node-workflow-${createCommands.length}',
      'name': command['name'],
      'availability': command['availability'],
      'agents': command['agents'],
      'connections': command['connections'],
      'signature': null,
    };
    return buildSimulatedWorkflowView(workflow, unsignedState);
  }
}

List<Object?> _readAgentNames(SimulatedCommand command) {
  final List<Object?> agentNames = <Object?>[];
  for (final Object? agent in command['agents']! as List<Object?>) {
    agentNames.add((agent! as Map<String, Object?>)['name']);
  }
  return agentNames;
}

void main() {
  test(
    'test_create_workflow_property_sends_graph_and_keeps_node_id',
    () async {
      final Random random = seededRandom(9921);
      final _CreatingNode creatingNode = _CreatingNode();
      final NodeBackedWorkflowRepository repository =
          NodeBackedWorkflowRepository(
            channel: creatingNode.channel,
            workspaceRepository: buildSingleWorkspaceRepository(),
          );

      for (int i = 0; i < propertyIterations; i += 1) {
        final Workflow unsaved = buildUnsavedWorkflow(
          random,
          availability: OnlyWorkspaces(const <WorkspaceId>[
            harnessWorkspaceId,
          ]),
        );

        final Workflow created = await repository.createWorkflow(unsaved);

        final SimulatedCommand sent = creatingNode.createCommands.last;
        expect(sent['workspace_id'], harnessWorkspaceId.value);
        expect(sent['name'], unsaved.name);
        expect(_readAgentNames(sent), <Object?>[
          for (final WorkflowAgent agent in unsaved.agents) agent.name,
        ]);
        expect(created.id.value, 'node-workflow-${i + 1}');
        expect(repository.findWorkflow(created.id).name, unsaved.name);
      }
      expect(repository.listWorkflows().length, propertyIterations);
      repository.dispose();
    },
  );

  test('test_create_workflow_property_sealed_for_its_workspace', () async {
    final Random random = seededRandom(9928);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SeededWorkspaces seeded = seedRandomWorkspaces(random);
      final WorkspaceId workspaceId = pickOne(random, seeded.workspaces).id;
      final _CreatingNode creatingNode = _CreatingNode();
      final NodeBackedWorkflowRepository repository =
          NodeBackedWorkflowRepository(
            channel: creatingNode.channel,
            workspaceRepository: seeded.repository,
          );

      await repository.createWorkflow(
        buildUnsavedWorkflow(
          random,
          availability: OnlyWorkspaces(<WorkspaceId>[workspaceId]),
        ),
      );

      final SimulatedCommand sent = creatingNode.createCommands.single;
      expect(sent['workspace_id'], workspaceId.value);
      repository.dispose();
    }
  });
}
