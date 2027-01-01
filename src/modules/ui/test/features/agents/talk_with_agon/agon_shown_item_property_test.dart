import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_lookup.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_shown_page.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/agon_item_arguments.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';

const int _mostNames = 10000;

JsonObject _readShownPage(AppRoute route, AppDependencies dependencies) {
  final String message = addShownPage(
    message: '',
    route: route,
    dependencies: dependencies,
  );
  return decodeObject(jsonDecode(message.substring(message.indexOf('{'))));
}

void main() {
  test('test_add_shown_page_property_open_items_are_named', () async {
    final Random random = seededRandom(90132);
    for (final AgonItemKind kind in AgonItemKind.values) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final AgonItem item = await saveAgonItem(
        kind: kind,
        title: 'item-${random.nextInt(1000)}',
        dependencies: dependencies,
      );

      final JsonObject shown = _readShownPage(
        findAgonItemPage(item: item, dependencies: dependencies),
        dependencies,
      );

      expect(shown['section'], kind.section.label);
      expect(shown['item'], encodeAgonItem(item));
    }
  });

  test(
    'test_add_shown_page_property_runs_are_named_with_their_task',
    () async {
      final AppDependencies dependencies = buildGalleryDependencies();
      final AgonItem task = await saveAgonItem(
        kind: AgonItemKind.task,
        title: 'Fix login',
        dependencies: dependencies,
      );
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final Run run = await dependencies.taskRepository.startTask(
          TaskId(task.id),
        );
        final JsonObject shown = _readShownPage(
          TaskRunRoute(run.id),
          dependencies,
        );
        await dependencies.taskRepository.cancelRun(run.id);

        expect(shown['run_id'], run.id.value);
        expect(shown['item'], encodeAgonItem(task));
      }
    },
  );

  test('test_add_shown_page_property_files_and_requirements_are_named', () {
    final Random random = seededRandom(90133);
    final AppDependencies dependencies = buildGalleryDependencies();
    final Project project = dependencies.projectRepository
        .listProjects(dependencies.workspaceRepository.currentWorkspace().id)
        .first;

    for (int i = 0; i < propertyIterations; i += 1) {
      final ProjectFilesRoute filesRoute = ProjectFilesRoute(
        projectId: project.id,
        repositoryAddress: 'github.com/acme/app-${random.nextInt(_mostNames)}',
      );
      final RepositoryFileRoute fileRoute = RepositoryFileRoute(
        filesRoute: filesRoute,
        source: FilesFromRunner(
          runnerId: DeviceId(randomText(random)),
          runnerName: randomText(random),
          branches: const <String>[],
          taskBranches: const <String>[],
        ),
        branch: 'feature/step-${random.nextInt(_mostNames)}',
        path: 'lib/page_${random.nextInt(_mostNames)}.dart',
      );
      final JsonObject shownFiles = _readShownPage(filesRoute, dependencies);
      final JsonObject shownFile = _readShownPage(fileRoute, dependencies);
      final JsonObject shownRequirements = _readShownPage(
        ProjectRequirementsRoute(projectId: project.id),
        dependencies,
      );

      expect(shownFiles['repository'], filesRoute.repositoryAddress);
      expect(shownFile['repository'], filesRoute.repositoryAddress);
      expect(shownFile['branch'], fileRoute.branch);
      expect(shownFile['file'], fileRoute.path);
      expect(shownRequirements['page'], 'requirements');
      for (final JsonObject shown in <JsonObject>[
        shownFiles,
        shownFile,
        shownRequirements,
      ]) {
        expect(decodeObject(shown['item'])['id'], project.id.value);
      }
    }
  });

  test('test_add_shown_page_property_pages_without_item_name_none', () {
    final Random random = seededRandom(90134);
    final AppDependencies dependencies = buildGalleryDependencies();

    for (int i = 0; i < propertyIterations; i += 1) {
      final String deviceId = 'device-${random.nextInt(_mostNames)}';
      final JsonObject shown = _readShownPage(
        RunnerDetailRoute(DeviceId(deviceId)),
        dependencies,
      );

      expect(shown['device_id'], deviceId);
      expect(shown.containsKey('item'), isFalse);
    }
    for (final AppRoute route in const <AppRoute>[
      WorkspaceSwitcherRoute(),
      PairingCodeRoute(),
      PairingApprovalRoute(),
      SetupRoleRoute(),
    ]) {
      expect(_readShownPage(route, dependencies), <String, Object?>{
        'workspace': describeOpenWorkspace(dependencies),
        'section': route.section.label,
        'written_on': dependencies.deviceRepository.currentDevice().id.value,
      });
    }
  });
}
