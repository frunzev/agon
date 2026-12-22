import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/data/node_backed/mapping.dart';

import '../../bridge/support/random_catalog_json.dart';
import '../../support/random_inputs.dart';
import 'support/random_mapped_repositories.dart';

void main() {
  test('test_map_workspace_from_node_property_keeps_every_field', () {
    final Random random = seededRandom(9108);
    for (int i = 0; i < propertyIterations; i += 1) {
      final node.Workspace wire = node.Workspace.fromJson(
        randomWorkspaceJson(random),
      );
      final Workspace workspace = mapWorkspaceFromNode(wire);
      expect(workspace.id, wire.id);
      expect(workspace.name, wire.name);
      expect(workspace.appServerAddress, wire.appServerAddress);
      expect(workspace.approvalPolicy, wire.approvalPolicy);
      expect(workspace.protectedFiles, wire.protectedFiles);
    }
  });

  test('test_map_workspace_from_node_property_patterns_are_frozen', () {
    final Random random = seededRandom(9130);
    for (int i = 0; i < propertyIterations; i += 1) {
      final node.Workspace wire = node.Workspace.fromJson(
        randomWorkspaceJson(random),
      );
      final Workspace workspace = mapWorkspaceFromNode(wire);
      expect(
        () => workspace.protectedFiles.add(randomText(random)),
        throwsUnsupportedError,
      );
    }
  });

  test('test_map_repository_to_node_property_round_trips', () {
    final Random random = seededRandom(9109);
    for (int i = 0; i < propertyIterations; i += 1) {
      final (:node.Repository wire, :Repository repository) =
          mapRandomWireRepository(random);
      expect(mapRepositoryToNode(repository).toJson(), wire.toJson());
    }
  });

  test('test_map_repository_from_node_property_keeps_address', () {
    final Random random = seededRandom(9110);
    for (int i = 0; i < propertyIterations; i += 1) {
      final (:node.Repository wire, :Repository repository) =
          mapRandomWireRepository(random);
      expect(repository.address, wire.address);
      expect(repository.defaultBranch, wire.defaultBranch);
    }
  });

  test('test_map_project_from_node_property_keeps_every_field', () {
    final Random random = seededRandom(9111);
    for (int i = 0; i < propertyIterations; i += 1) {
      final node.Project wire = node.Project.fromJson(
        randomProjectJson(random),
      );
      final Project project = mapProjectFromNode(wire);
      expect(project.id, wire.id);
      expect(project.workspaceId, wire.workspaceId);
      expect(project.name, wire.name);
      expect(project.approvalPolicy, wire.approvalPolicy);
      final List<Object?> repositories = <Object?>[
        for (final Repository repository in project.repositories)
          mapRepositoryToNode(repository).toJson(),
      ];
      expect(repositories, wire.toJson()['repositories']);
    }
  });
}
