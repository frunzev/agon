import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/screens/projects/project_creation.dart';

import '../../support/random_inputs.dart';

const List<String> _refusedNames = <String>['', 'Has Space', 'UPPER', '-é-'];
const int _largestRepositoryCount = 4;

DraftedProject _randomDraftedProject(Random random, {required String name}) {
  final int repositoryCount = random.nextInt(_largestRepositoryCount);
  return DraftedProject(
    name: name,
    repositories: <RepositoryDraft>[
      for (int i = 0; i < repositoryCount; i += 1)
        RepositoryDraft(
          address: 'github.com/acme/repo-$i',
          defaultBranch: 'main',
        ),
    ],
    agentAccess: pickOne(random, AgentAccess.values),
    approvalPolicy: pickOne(random, <ApprovalPolicy?>[
      null,
      ...ApprovalPolicy.values,
    ]),
  );
}

String _randomValidName(Random random) {
  return 'project-${random.nextInt(100000)}';
}

Future<Project> _createIn(
  AppDependencies dependencies,
  DraftedProject drafted,
) {
  return createProjectInCurrentWorkspace(
    drafted: drafted,
    projectRepository: dependencies.projectRepository,
    workspaceRepository: dependencies.workspaceRepository,
  );
}

void main() {
  test(
    'test_create_project_in_current_workspace_property_keeps_the_draft',
    () async {
      final Random random = seededRandom(53001);

      for (int i = 0; i < propertyIterations; i += 1) {
        final AppDependencies dependencies = buildGalleryDependencies();
        final DraftedProject drafted = _randomDraftedProject(
          random,
          name: _randomValidName(random),
        );

        final Project created = await _createIn(dependencies, drafted);

        expect(
          created.workspaceId,
          dependencies.workspaceRepository.currentWorkspace().id,
        );
        expect(created.name, drafted.name);
        expect(created.approvalPolicy, drafted.approvalPolicy);
        expect(
          created.repositories.map(
            (Repository repository) => repository.address,
          ),
          drafted.repositories.map(
            (RepositoryDraft repository) => repository.address,
          ),
        );
        for (final Repository repository in created.repositories) {
          expect(repository.agentAccess, drafted.agentAccess);
        }
      }
    },
  );

  test('test_create_project_in_current_workspace_property_adds_one', () async {
    final Random random = seededRandom(53002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final WorkspaceId currentId = dependencies.workspaceRepository
          .currentWorkspace()
          .id;
      final List<Project> currentBefore = dependencies.projectRepository
          .listProjects(currentId);
      final List<Project> otherBefore = dependencies.projectRepository
          .listProjects(GalleryWorkspaceIds.personal);

      final Project created = await _createIn(
        dependencies,
        _randomDraftedProject(random, name: _randomValidName(random)),
      );

      expect(dependencies.projectRepository.listProjects(currentId), <Project>[
        ...currentBefore,
        created,
      ]);
      expect(
        dependencies.projectRepository.listProjects(
          GalleryWorkspaceIds.personal,
        ),
        otherBefore,
      );
    }
  });

  test(
    'test_create_project_in_current_workspace_property_refusal_adds_none',
    () async {
      final Random random = seededRandom(53003);

      for (int i = 0; i < propertyIterations; i += 1) {
        final AppDependencies dependencies = buildGalleryDependencies();
        final WorkspaceId currentId = dependencies.workspaceRepository
            .currentWorkspace()
            .id;
        final List<Project> before = dependencies.projectRepository
            .listProjects(currentId);

        await expectLater(
          _createIn(
            dependencies,
            _randomDraftedProject(
              random,
              name: pickOne(random, _refusedNames),
            ),
          ),
          throwsA(isA<PeopleFacingRefusal>()),
        );

        expect(dependencies.projectRepository.listProjects(currentId), before);
      }
    },
  );
}
