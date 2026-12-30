import 'dart:math';

import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/data/rules/record_lists.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../fakes/support/project_inputs.dart';
import 'support/project_contract_rigs.dart';

const String _testPrefix =
    'test_project_repository_update_repository_property';

ProjectDraft _randomDraftWithRepositories(
  Random random,
  ProjectContractWorld world,
) {
  ProjectDraft draft = randomContractProjectDraft(random, world);
  while (draft.repositories.isEmpty) {
    draft = randomContractProjectDraft(random, world);
  }
  return draft;
}

void main() {
  test('${_testPrefix}_only_that_one_changes_and_keeps_its_place', () async {
    final Random random = seededRandom(85741);
    for (int i = 0; i < projectSequenceIterations; i += 1) {
      final ProjectContractWorld world = await buildProjectContractWorld(
        random,
      );
      final ProjectDraft draft = _randomDraftWithRepositories(random, world);
      final Repository before = pickOne(random, draft.repositories);
      final Repository after = randomRepositoryAt(random, before.address);
      final Repository sent = Repository(
        address: spellAddressDifferently(random, before.address),
        defaultBranch: after.defaultBranch,
        agentAccess: after.agentAccess,
      );
      final ApprovalPolicy? policy = pickOne(random, projectPolicyChoices);
      final List<Repository> expected = replaceRecord(
        draft.repositories,
        matches: (Repository listed) => listed.address == before.address,
        replacement: after,
      );

      for (final NamedProjectRepository implementation
          in world.implementations) {
        final ProjectRepository projects = implementation.repository;
        final Project created = await projects.createProject(draft);
        await projects.updateProject(
          created.id,
          name: draft.name,
          approvalPolicy: policy,
        );
        final Project updated = await projects.updateRepository(
          created.id,
          sent,
        );
        final Project stored = projects.findProject(created.id);

        expect(stored.name, draft.name, reason: implementation.name);
        expect(stored.approvalPolicy, policy, reason: implementation.name);
        expect(
          updated.repositories.map(describeRepository),
          expected.map(describeRepository),
          reason: implementation.name,
        );
        expect(
          stored.repositories.map(describeRepository),
          expected.map(describeRepository),
          reason: implementation.name,
        );
      }
      expectProjectListingsAgree(world);
      closeProjectContractWorld(world);
    }
  });

  test('${_testPrefix}_absent_addresses_are_refused_without_change', () async {
    final Random random = seededRandom(85742);
    for (int i = 0; i < projectSequenceIterations; i += 1) {
      final ProjectContractWorld world =
          await buildProjectWorldAfterRandomSteps(random);
      final Project? project = pickSeededProject(random, world);
      final Repository absent = randomRepositoryAt(
        random,
        randomCanonicalAddress(random),
      );
      if (project == null) {
        closeProjectContractWorld(world);
        continue;
      }

      await expectProjectStepRefused(
        world,
        (ProjectRepository repository) =>
            repository.updateRepository(project.id, absent),
      );
      closeProjectContractWorld(world);
    }
  });

  test('${_testPrefix}_unknown_projects_are_refused_alike', () async {
    final Random random = seededRandom(85743);
    for (int i = 0; i < projectSequenceIterations; i += 1) {
      final Repository repository = randomRepositoryAt(
        random,
        randomCanonicalAddress(random),
      );
      await expectMissingProjectRefused(
        random,
        (ProjectId projectId) =>
            (ProjectRepository projects) =>
                projects.updateRepository(projectId, repository),
      );
    }
  });
}
