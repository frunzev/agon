import 'dart:math';

import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/node_backed.dart';

import '../../../bridge/support/scripted_node_transport.dart';
import '../../../support/memory_workspace_choice_store.dart';
import 'simulated_catalog_node.dart';
import 'simulated_workflow_node.dart';
import 'workflow_workspace_rig.dart';

const int _largestCatalogWorkspaceCount = 3;
const int _largestWorkflowCount = 5;
const Duration _workspaceRetryInterval = Duration(seconds: 30);

typedef CatalogWorkflowRig = ({
  SimulatedWorkflowNode simulated,
  ScriptedNodeTransport workflowTransport,
  NodeBackedWorkspaceRepository workspaces,
  NodeBackedWorkflowRepository repository,
});

CatalogWorkflowRig openCatalogWorkflowRig(Random random) {
  final SimulatedCatalogNode catalog = SimulatedCatalogNode(hasAccount: true);
  final int workspaceCount = 1 + random.nextInt(_largestCatalogWorkspaceCount);
  final List<WorkspaceId> workspaceIds = <WorkspaceId>[
    for (int index = 0; index < workspaceCount; index += 1)
      WorkspaceId(catalog.addWorkspace('place-$index')['id']! as String),
  ];
  final SimulatedWorkflowNode simulated = SimulatedWorkflowNode(
    pollsBeforeDraftIsDone: 0,
  );
  final int workflowCount = random.nextInt(_largestWorkflowCount + 1);
  for (int index = 0; index < workflowCount; index += 1) {
    seedWorkflowAvailableOver(random, simulated, workspaceIds);
  }
  final NodeBackedWorkspaceRepository workspaces =
      NodeBackedWorkspaceRepository(
        channel: catalog.channel,
        clock: FixedClock(DateTime.utc(2026, 11, 7)),
        retryInterval: _workspaceRetryInterval,
        choiceStore: MemoryWorkspaceChoiceStore(chosenWorkspaceId: null),
      );
  final ScriptedNodeTransport workflowTransport = ScriptedNodeTransport(
    answer: simulated.answer,
  );
  final NodeBackedWorkflowRepository repository = NodeBackedWorkflowRepository(
    channel: NodeCommandChannel(transport: workflowTransport),
    workspaceRepository: workspaces,
    draftPollInterval: Duration.zero,
  );
  return (
    simulated: simulated,
    workflowTransport: workflowTransport,
    workspaces: workspaces,
    repository: repository,
  );
}
