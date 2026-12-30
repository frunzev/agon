import 'dart:math';

import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../fakes/support/project_inputs.dart';
import 'support/project_contract_rigs.dart';

const String _typePrefix = 'test_project_repository_update_project';
const int _nameCount = 1000;
const List<String> _refusedNames = <String>['', '  ', 'Has Space', 'a_b'];

typedef _SeededProject = ({ProjectContractWorld world, Project project});

Future<_SeededProject> _openWorldWithProject(Random random) async {
  while (true) {
    final ProjectContractWorld world = await buildProjectWorldAfterRandomSteps(
      random,
    );
    final Project? project = pickSeededProject(random, world);
    if (project != null) {
      return (world: world, project: project);
    }
    closeProjectContractWorld(world);
  }
}

void main() {
  test(
    '${_typePrefix}_property_the_repositories_and_the_place_stay',
    () async {
      final Random random = seededRandom(85731);
      for (int i = 0; i < projectSequenceIterations; i += 1) {
        final _SeededProject seeded = await _openWorldWithProject(random);
        final Project before = seeded.project;
        final String name = 'renamed-${random.nextInt(_nameCount)}';
        final ApprovalPolicy? policy = pickOne(random, projectPolicyChoices);

        for (final NamedProjectRepository implementation
            in seeded.world.implementations) {
          final Project updated = await implementation.repository
              .updateProject(
                before.id,
                name: ' $name ',
                approvalPolicy: policy,
              );

          final Project stored = implementation.repository.findProject(
            before.id,
          );
          expect(describeProject(stored), describeProject(updated));
          expect(stored.name, name, reason: implementation.name);
          expect(stored.approvalPolicy, policy, reason: implementation.name);
          expect(stored.workspaceId, before.workspaceId);
          expect(listAddresses(stored), listAddresses(before));
        }
        expectProjectListingsAgree(seeded.world);
        closeProjectContractWorld(seeded.world);
      }
    },
  );

  test('${_typePrefix}_property_a_refused_name_changes_nothing', () async {
    final Random random = seededRandom(85732);
    for (int i = 0; i < projectSequenceIterations; i += 1) {
      final _SeededProject seeded = await _openWorldWithProject(random);
      final Project before = seeded.project;
      final String refusedName = pickOne(random, _refusedNames);

      final List<ProjectStepOutcome> outcomes = await runOnProjectRepositories(
        seeded.world,
        (ProjectRepository projects) => projects.updateProject(
          before.id,
          name: refusedName,
          approvalPolicy: pickOne(random, projectPolicyChoices),
        ),
      );

      for (final ProjectStepOutcome outcome in outcomes) {
        expect(outcome.failure, isA<StateError>(), reason: '$outcome');
      }
      for (final NamedProjectRepository implementation
          in seeded.world.implementations) {
        final Project after = implementation.repository.findProject(before.id);
        expect(describeProject(after), describeProject(before));
      }
      closeProjectContractWorld(seeded.world);
    }
  });

  test(
    '${_typePrefix}_property_an_unknown_project_is_refused_alike',
    () async {
      final Random random = seededRandom(85733);
      for (int i = 0; i < projectSequenceIterations; i += 1) {
        final String name = 'renamed-${random.nextInt(_nameCount)}';
        await expectMissingProjectRefused(
          random,
          (ProjectId projectId) =>
              (ProjectRepository projects) => projects.updateProject(
                projectId,
                name: name,
                approvalPolicy: null,
              ),
        );
      }
    },
  );
}
