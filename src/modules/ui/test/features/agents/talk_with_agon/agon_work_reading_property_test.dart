import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_work_reading.dart';
import 'package:agent_orchestration/features/projects/add_project/project_text.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/agon/agon_work.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping/workspace_mapping.dart';
import 'package:agent_orchestration/shared/presentation/work_fields.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/fakes/support/project_inputs.dart';
import '../../../support/agon_item_arguments.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';

const List<String> _repositoryCommands = <String>[
  'create_repository',
  'update_repository',
];

JsonObject _writeRepository(Repository repository) {
  return mapRepositoryToNode(repository).toJson();
}

List<String> _listShownFields(AgonWork work) {
  return <String>[
    for (final ItemField field in work.otherFields)
      '${field.label}: ${field.text}',
  ];
}

List<String> _listExpectedFields(Repository repository) {
  return <String>[
    'Repo: ${repository.address}',
    'Branch: ${repository.defaultBranch}',
    'Agents can: ${describeAgentAccess(repository.agentAccess)}',
  ];
}

void main() {
  test('test_read_agon_work_property_a_task_tells_how_it_runs_before_what_'
      'to_do', () {
    final Random random = seededRandom(90313);
    final AppDependencies dependencies = buildGalleryDependencies();

    for (int i = 0; i < propertyIterations; i += 1) {
      final String details = random.nextBool() ? '' : randomText(random);
      final JsonObject task = <String, Object?>{
        ...buildAgonTask(
          title: randomText(random),
          projectId: GalleryProjectIds.acmeApp.value,
          dependencies: dependencies,
        ),
        'details': details,
      };
      final AgonWork work = readAgonWork(
        action: AgonAction(
          name: 'create_task',
          arguments: <String, Object?>{'task': task},
        ),
        kind: AgonItemKind.task,
        dependencies: dependencies,
      );

      expect(work.fields.map((ItemField field) => field.label), <String>[
        'Title',
        'Project',
        'Done by',
        'Runs on',
        'Agents run in',
        if (details.isNotEmpty) 'Details',
      ]);
    }
  });

  test('test_read_agon_work_property_a_repository_shows_its_branch_and_what_'
      'agents_may_do', () {
    final Random random = seededRandom(90311);
    final AppDependencies dependencies = buildGalleryDependencies();

    for (int i = 0; i < propertyIterations; i += 1) {
      final Repository repository = randomRepositoryAt(
        random,
        randomCanonicalAddress(random),
      );
      final AgonWork work = readAgonWork(
        action: AgonAction(
          name: pickOne(random, _repositoryCommands),
          arguments: <String, Object?>{
            'project_id': GalleryProjectIds.acmeApp.value,
            'repository': _writeRepository(repository),
          },
        ),
        kind: AgonItemKind.project,
        dependencies: dependencies,
      );

      expect(_listShownFields(work), _listExpectedFields(repository));
    }
  });

  test('test_read_agon_work_property_a_new_project_shows_all_of_its_'
      'repositories', () {
    final Random random = seededRandom(90312);
    final AppDependencies dependencies = buildGalleryDependencies();

    for (int i = 0; i < propertyIterations; i += 1) {
      final String name = randomText(random);
      final List<Repository> repositories = randomDistinctRepositories(random);
      final AgonWork work = readAgonWork(
        action: AgonAction(
          name: 'create_project',
          arguments: <String, Object?>{
            'name': name,
            'repositories': <JsonObject>[
              for (final Repository repository in repositories)
                _writeRepository(repository),
            ],
          },
        ),
        kind: AgonItemKind.project,
        dependencies: dependencies,
      );

      expect(work.name, name);
      expect(_listShownFields(work), <String>[
        for (final Repository repository in repositories)
          ..._listExpectedFields(repository),
      ]);
    }
  });
}
