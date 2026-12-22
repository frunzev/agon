import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';

import '../../node_backed/support/simulated_catalog_node.dart';
import 'workspace_inputs.dart';
import 'workspace_scope_inputs.dart';

typedef CatalogRecordSeeder = void Function(
  Random random,
  SimulatedCatalogNode simulated,
  int index,
);

SimulatedCatalogNode seedSimulatedCatalog(
  Random random, {
  required int largestSeededCount,
  required CatalogRecordSeeder seedRecord,
}) {
  final SimulatedCatalogNode simulated = SimulatedCatalogNode(
    hasAccount: true,
  );
  final int seededCount = random.nextInt(largestSeededCount + 1);
  for (int index = 0; index < seededCount; index += 1) {
    seedRecord(random, simulated, index);
  }
  return simulated;
}

typedef CatalogOverRandomWorkspaces = ({
  FakeWorkspaceRepository workspaces,
  List<WorkspaceId> workspaceIds,
  SimulatedCatalogNode simulated,
});

CatalogOverRandomWorkspaces openCatalogOverRandomWorkspaces(Random random) {
  final SeededWorkspaces seeded = seedRandomWorkspaces(random);
  return (
    workspaces: seeded.repository,
    workspaceIds: listWorkspaceIds(seeded.workspaces),
    simulated: SimulatedCatalogNode(hasAccount: true),
  );
}
