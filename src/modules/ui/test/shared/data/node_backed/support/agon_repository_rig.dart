import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';

import '../../../../support/random_inputs.dart';
import 'instant_polling_repositories.dart';
import 'node_backed_harness.dart';
import 'simulated_agon_node.dart';
import 'simulated_catalog_node.dart';
import 'simulated_node_replies.dart';
import 'unloaded_workspace_repositories.dart';

String randomAgonMessage(Random random) => 'ask ${randomText(random)}';

final class LoadedContents implements NodeSynchronized {
  LoadedContents(this._workspaces);

  final WorkspaceRepository _workspaces;
  WorkspaceId? loadedWorkspaceId;

  @override
  Future<void> load() async {
    loadedWorkspaceId = _workspaces.currentWorkspace().id;
  }

  @override
  Future<void> applyChange(node.ChangeTopic topic) => load();
}

final class AgonRepositoryRig {
  AgonRepositoryRig(Random random)
    : this._over(SimulatedAgonNode(random), buildSingleWorkspaceRepository());

  AgonRepositoryRig.withoutWorkspace(Random random)
    : this._over(
        SimulatedAgonNode(random),
        buildUnloadedWorkspaceRepository(
          SimulatedCatalogNode(hasAccount: false).channel,
        ),
      );

  AgonRepositoryRig._over(this.simulated, this.workspaces) {
    agon = NodeBackedAgonRepository(
      channel: buildSimulatedChannel(simulated.answer),
      taskRepository: buildInstantPollingTaskRepository(
        answer: simulated.answer,
        workspaces: workspaces,
        clock: const SystemClock(),
      ),
      workspaceRepository: workspaces,
      workspaceContents: <NodeSynchronized>[contents],
    );
  }

  final SimulatedAgonNode simulated;
  final WorkspaceRepository workspaces;
  late final LoadedContents contents = LoadedContents(workspaces);
  late final NodeBackedAgonRepository agon;

  Future<void> close() async {
    simulated.chat = null;
    await agon.load();
    agon.dispose();
  }
}
