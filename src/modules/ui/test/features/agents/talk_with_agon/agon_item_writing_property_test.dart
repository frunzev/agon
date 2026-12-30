import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_lookup.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/rules/record_lists.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/fakes/support/project_inputs.dart';
import '../../../support/agon_item_arguments.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import 'support/agon_command_runs.dart';

const List<AgonItemKind> _editedKinds = <AgonItemKind>[
  AgonItemKind.task,
  AgonItemKind.job,
  AgonItemKind.skill,
  AgonItemKind.rule,
];

Future<Project> _saveProject(AppDependencies dependencies, int number) async {
  final AgonItem saved = await saveAgonItem(
    kind: AgonItemKind.project,
    title: 'Item $number',
    dependencies: dependencies,
  );
  return dependencies.projectRepository.findProject(ProjectId(saved.id));
}

String _randomTitle(Random random, int number) {
  return 'Item $number ${random.nextInt(1000)}';
}

void main() {
  test('test_update_item_property_changes_the_same_item', () async {
    final Random random = seededRandom(90201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final AgonItemKind kind = pickOne(random, _editedKinds);
      final AgonItem created = await saveAgonItem(
        kind: kind,
        title: _randomTitle(random, i),
        dependencies: dependencies,
      );
      final String nextTitle = _randomTitle(random, i + propertyIterations);

      final String changedId = await writeAsAgon(
        'update_${kind.wireName}',
        dependencies,
        <String, Object?>{
          ...buildAgonItemArguments(
            kind: kind,
            title: nextTitle,
            dependencies: dependencies,
          ),
          nameIdField(kind): created.id,
        },
      );
      final AgonItem changed = findAgonItem(
        kind: kind,
        id: changedId,
        dependencies: dependencies,
      );

      expect(changedId, created.id);
      expect(changed.title, nameAgonItem(kind, nextTitle));
    }
  });

  test('test_save_workflow_property_changes_the_same_workflow', () async {
    final Random random = seededRandom(90202);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final AgonItem created = await saveAgonItem(
        kind: AgonItemKind.workflow,
        title: 'Item $i',
        dependencies: dependencies,
      );
      final String nextName = 'next-${random.nextInt(1000)}';
      final String savedId = await writeAsAgon(
        'save_workflow',
        dependencies,
        <String, Object?>{
          'workflow': <String, Object?>{
            ...buildAgonItemArguments(
              kind: AgonItemKind.workflow,
              title: nextName,
              dependencies: dependencies,
            ),
            'id': created.id,
          },
        },
      );

      expect(savedId, created.id);
      expect(
        dependencies.workflowRepository.findWorkflow(WorkflowId(savedId)).name,
        nextName,
      );
    }
  });

  test('test_update_project_property_the_repositories_stay', () async {
    final Random random = seededRandom(90204);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final Project before = await _saveProject(dependencies, i);
      final String nextName = 'next-${random.nextInt(1000)}';
      final ApprovalPolicy? policy = pickOne(random, <ApprovalPolicy?>[
        null,
        ...ApprovalPolicy.values,
      ]);

      final String changedId = await writeAsAgon(
        'update_project',
        dependencies,
        <String, Object?>{
          'project_id': before.id.value,
          'name': nextName,
          'approval_policy': policy?.wireName,
        },
      );

      final Project after = dependencies.projectRepository.findProject(
        before.id,
      );
      expect(changedId, before.id.value);
      expect(after.name, nextName);
      expect(after.approvalPolicy, policy);
      expect(after.repositories, before.repositories);
    }
  });

  test('test_update_project_property_a_missing_policy_is_refused', () async {
    final Random random = seededRandom(90205);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final Project before = await _saveProject(dependencies, i);

      await expectLater(
        writeAsAgon('update_project', dependencies, <String, Object?>{
          'project_id': before.id.value,
          'name': 'next-${random.nextInt(1000)}',
        }),
        throwsFormatException,
      );

      expect(
        dependencies.projectRepository.findProject(before.id).name,
        before.name,
      );
    }
  });

  test('test_update_repository_property_only_that_one_changes', () async {
    final Random random = seededRandom(90206);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final Project saved = await _saveProject(dependencies, i);
      final Project before = await dependencies.projectRepository
          .addRepository(
            saved.id,
            randomRepositoryAt(random, describeRepositoryOf('added-$i')),
          );
      final Repository chosen = pickOne(random, before.repositories);
      final Repository next = randomRepositoryAt(random, chosen.address);

      final String changedId = await writeAsAgon(
        'update_repository',
        dependencies,
        <String, Object?>{
          'project_id': before.id.value,
          'repository': <String, Object?>{
            'address': next.address,
            'default_branch': next.defaultBranch,
            'agent_access': next.agentAccess.wireName,
          },
        },
      );

      final Project after = dependencies.projectRepository.findProject(
        before.id,
      );
      final List<Repository> expected = replaceRecord(
        before.repositories,
        matches: (Repository listed) => listed.address == chosen.address,
        replacement: next,
      );
      expect(changedId, before.id.value);
      expect(
        after.repositories.map(describeRepository),
        expected.map(describeRepository),
      );
    }
  });

  test('test_add_repository_property_removing_it_undoes_it', () async {
    final Random random = seededRandom(90203);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final AgonItem project = await saveAgonItem(
        kind: AgonItemKind.project,
        title: 'Item $i',
        dependencies: dependencies,
      );
      final String address = describeRepositoryOf(
        'added-${random.nextInt(1000)}',
      );
      List<String> listAddresses() {
        final Project saved = dependencies.projectRepository.findProject(
          ProjectId(project.id),
        );
        return saved.repositories
            .map((Repository repository) => repository.address)
            .toList();
      }

      final List<String> before = listAddresses();
      await writeAsAgon('create_repository', dependencies, <String, Object?>{
        'project_id': project.id,
        'repository': <String, Object?>{
          'address': address,
          'default_branch': 'main',
          'agent_access': 'read_only',
        },
      });
      expect(listAddresses(), <String>[...before, address]);

      await writeAsAgon('remove_repository', dependencies, <String, Object?>{
        'project_id': project.id,
        'address': address,
      });
      expect(listAddresses(), before);
    }
  });

  test('test_delete_item_property_the_item_is_gone', () async {
    for (final AgonItemKind kind in AgonItemKind.values) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final AgonItem created = await saveAgonItem(
        kind: kind,
        title: 'Saved item',
        dependencies: dependencies,
      );
      final JsonObject arguments = <String, Object?>{
        nameIdField(kind): created.id,
      };

      await removeAsAgon(kind, dependencies, arguments);

      expect(
        () => findAgonItem(
          kind: kind,
          id: created.id,
          dependencies: dependencies,
        ),
        throwsA(isA<RecordNotFound>()),
        reason: kind.wireName,
      );
    }
  });
}
