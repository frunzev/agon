import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/people_facing_refusal_matchers.dart';
import '../../../support/random_inputs.dart';
import 'support/opened_project_repositories.dart';
import 'support/simulated_catalog_node.dart';

const int _followIterations = 10;
const int _followPumps = 200;

typedef _RepositoryPick = ({
  Repository repository,
  List<Repository> listedRepositories,
  bool isListed,
});

Repository _randomRepository(Random random) {
  return Repository(
    address: 'github.com/example/repository-${random.nextInt(8)}',
    defaultBranch: pickOne(random, <String>['main', 'develop']),
    agentAccess: pickOne(random, AgentAccess.values),
  );
}

_RepositoryPick _pickRepositoryForSite(Random random, OpenedSiteProject site) {
  final Repository repository = _randomRepository(random);
  final List<Repository> listedRepositories = site.opened.projects
      .findProject(site.project.id)
      .repositories;
  final bool isListed = listedRepositories.any(
    (Repository existing) => existing.address == repository.address,
  );
  return (
    repository: repository,
    listedRepositories: listedRepositories,
    isListed: isListed,
  );
}

List<String> _listNodeProjectIds(
  SimulatedCatalogNode simulated,
  WorkspaceId workspaceId,
) {
  final List<String> projectIds = <String>[
    for (final Map<String, Object?> project in simulated.projects)
      if (project['workspace_id'] == workspaceId.value)
        project['id']! as String,
  ];
  projectIds.sort();
  return projectIds;
}

List<String> _listProjectIds(
  NodeBackedProjectRepository projects,
  WorkspaceId workspaceId,
) {
  return <String>[
    for (final Project project in projects.listProjects(workspaceId))
      project.id.value,
  ];
}

void main() {
  test('test_list_projects_property_mirrors_node_per_workspace', () async {
    final Random random = seededRandom(9701);
    final SimulatedCatalogNode simulated = SimulatedCatalogNode(
      hasAccount: true,
    );
    simulated.addWorkspace('home');
    simulated.addWorkspace('office');
    final OpenedProjects opened = await openProjects(simulated);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workspace workspace = pickOne(
        random,
        opened.workspaces.listWorkspaces(),
      );
      if (random.nextBool()) {
        await opened.projects.createProject(
          ProjectDraft(
            workspaceId: workspace.id,
            name: 'project-$i',
            repositories: <Repository>[_randomRepository(random)],
            approvalPolicy: null,
          ),
        );
      } else {
        simulated.projects.add(<String, Object?>{
          'id': simulated.nextIdentifier('project'),
          'workspace_id': workspace.id.value,
          'name': 'remote-$i',
          'repositories': <Object?>[],
        });
        await opened.projects.applyChange(
          const node.AreaChanged(area: node.ChangeArea.projects),
        );
      }
      for (final Workspace listed in opened.workspaces.listWorkspaces()) {
        expect(
          _listProjectIds(opened.projects, listed.id),
          _listNodeProjectIds(simulated, listed.id),
        );
      }
    }
    closeProjects(opened);
  });

  test('test_create_project_property_is_found_or_rejected', () async {
    final Random random = seededRandom(9702);
    final SimulatedCatalogNode simulated = SimulatedCatalogNode(
      hasAccount: true,
    );
    final WorkspaceId workspaceId = WorkspaceId(
      simulated.addWorkspace('home')['id']! as String,
    );
    final OpenedProjects opened = await openProjects(simulated);

    for (int i = 0; i < propertyIterations; i += 1) {
      final bool isValid = random.nextBool();
      final String name = isValid ? 'site-$i' : 'Site ${randomText(random)}';
      final ProjectDraft draft = ProjectDraft(
        workspaceId: workspaceId,
        name: name,
        repositories: const <Repository>[],
        approvalPolicy: null,
      );
      if (!isValid) {
        await expectLater(
          opened.projects.createProject(draft),
          throwsPeopleFacingRefusal,
        );
        continue;
      }
      final Project created = await opened.projects.createProject(draft);
      expect(opened.projects.findProject(created.id).name, name);
    }
    expect(
      opened.projects.listProjects(workspaceId).length,
      simulated.projects.length,
    );
    closeProjects(opened);
  });

  test('test_add_repository_property_appends_each_address_once', () async {
    final Random random = seededRandom(9703);
    final OpenedSiteProject site = await openSiteProject();
    final OpenedProjects opened = site.opened;
    final ProjectId projectId = site.project.id;

    for (int i = 0; i < propertyIterations; i += 1) {
      final _RepositoryPick pick = _pickRepositoryForSite(random, site);
      if (pick.isListed) {
        await expectLater(
          opened.projects.addRepository(projectId, pick.repository),
          throwsStateError,
        );
        continue;
      }
      final Project updated = await opened.projects.addRepository(
        projectId,
        pick.repository,
      );
      expect(updated.repositories.length, pick.listedRepositories.length + 1);
      expect(updated.repositories.last.address, pick.repository.address);
    }
    await expectLater(
      opened.projects.addRepository(
        const ProjectId('missing'),
        _randomRepository(random),
      ),
      throwsA(isA<RecordNotFound>()),
    );
    closeProjects(opened);
  });

  test('test_remove_repository_property_keeps_the_others', () async {
    final Random random = seededRandom(9704);
    final OpenedSiteProject site = await openSiteProject();
    final OpenedProjects opened = site.opened;
    final Project project = site.project;

    for (int i = 0; i < propertyIterations; i += 1) {
      final _RepositoryPick pick = _pickRepositoryForSite(random, site);
      final Repository repository = pick.repository;

      if (!pick.isListed) {
        await opened.projects.addRepository(project.id, repository);
        continue;
      }

      final Project trimmed = await opened.projects.removeRepository(
        project.id,
        repository.address,
      );
      final List<String> expected = <String>[
        for (final Repository existing in pick.listedRepositories)
          if (existing.address != repository.address) existing.address,
      ];
      expect(
        trimmed.repositories.map((Repository kept) => kept.address),
        expected,
      );
      expect(
        opened.projects.findProject(project.id).repositories.length,
        expected.length,
      );
    }
    closeProjects(opened);
  });

  test('test_load_property_follows_workspace_changes', () async {
    final SimulatedCatalogNode simulated = SimulatedCatalogNode(
      hasAccount: false,
    );
    final OpenedProjects opened = await openProjects(simulated);
    expect(opened.workspaces.listWorkspaces(), isEmpty);

    for (int i = 0; i < _followIterations; i += 1) {
      simulated.hasAccount = true;
      final String workspaceId =
          simulated.addWorkspace('joined-$i')['id']! as String;
      simulated.projects.add(<String, Object?>{
        'id': simulated.nextIdentifier('project'),
        'workspace_id': workspaceId,
        'name': 'shared-$i',
        'repositories': <Object?>[],
      });
      await opened.workspaces.applyChange(
        const node.AreaChanged(area: node.ChangeArea.account),
      );
      await pumpEventQueue(times: _followPumps);
      expect(
        _listProjectIds(opened.projects, WorkspaceId(workspaceId)),
        _listNodeProjectIds(simulated, WorkspaceId(workspaceId)),
      );
    }
    closeProjects(opened);
  });
}
