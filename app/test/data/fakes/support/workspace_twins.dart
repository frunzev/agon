import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/node_backed.dart';

import '../../../support/memory_workspace_choice_store.dart';
import '../../node_backed/support/simulated_catalog_node.dart';

const Duration _retryInterval = Duration(seconds: 30);

typedef WorkspaceRepositoryTwin = ({
  FakeWorkspaceRepository fake,
  NodeBackedWorkspaceRepository nodeBacked,
});

Future<WorkspaceRepositoryTwin> loadWorkspaceTwin(
  SimulatedCatalogNode simulated,
) async {
  final NodeBackedWorkspaceRepository nodeBacked =
      NodeBackedWorkspaceRepository(
        channel: simulated.channel,
        clock: FixedClock(galleryNow),
        retryInterval: _retryInterval,
        choiceStore: MemoryWorkspaceChoiceStore(chosenWorkspaceId: null),
      );
  await nodeBacked.load();
  final FakeWorkspaceRepository fake = FakeWorkspaceRepository(
    workspaces: nodeBacked.listWorkspaces(),
    currentWorkspaceId: nodeBacked.currentWorkspace().id,
    appServerStatus: nodeBacked.findAppServerStatus(),
    appServerGroup: nodeBacked.findAppServerGroup(),
    currentDeviceId: const DeviceId(simulatedDeviceId),
    clock: FixedClock(galleryNow),
  );
  return (fake: fake, nodeBacked: nodeBacked);
}
