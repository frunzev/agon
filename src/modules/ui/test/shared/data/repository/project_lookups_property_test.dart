import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/repository/project_lookups.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/sample_scopes.dart';

const int _largestProjectCount = 8;
const ProjectId _unlistedProjectId = ProjectId('unlisted-project');

final class _ListedProjects with ProjectLookups {
  _ListedProjects(this.storedProjects);

  @override
  final List<Project> storedProjects;
}

List<Project> _randomProjects(Random random) {
  final int count = random.nextInt(_largestProjectCount + 1);
  return <Project>[
    for (int index = 0; index < count; index += 1)
      Project(
        id: ProjectId('project-$index'),
        workspaceId: pickOne(random, sampleWorkspaceIds),
        name: 'project-$index',
        repositories: const <Repository>[],
        approvalPolicy: null,
      ),
  ];
}

void main() {
  test('test_list_projects_property_keeps_workspace_projects_in_order', () {
    final Random random = seededRandom(9311);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Project> projects = _randomProjects(random);
      final WorkspaceId workspaceId = pickOne(random, sampleWorkspaceIds);
      final _ListedProjects lookups = _ListedProjects(projects);

      final List<Project> listed = lookups.listProjects(workspaceId);

      final List<Project> expected = <Project>[
        for (final Project project in projects)
          if (project.workspaceId == workspaceId) project,
      ];
      expect(listed, orderedEquals(expected));
      expect(listed.clear, throwsUnsupportedError);
    }
  });

  test('test_find_project_property_finds_listed_and_refuses_others', () {
    final Random random = seededRandom(9312);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Project> projects = _randomProjects(random);
      final _ListedProjects lookups = _ListedProjects(projects);

      for (final Project project in projects) {
        expect(lookups.findProject(project.id), same(project));
      }
      expect(
        () => lookups.findProject(_unlistedProjectId),
        throwsA(
          isA<RecordNotFound>().having(
            (RecordNotFound error) => error.kind,
            'kind',
            'project',
          ),
        ),
      );
    }
  });
}
