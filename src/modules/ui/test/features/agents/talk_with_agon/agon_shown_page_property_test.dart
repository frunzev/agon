import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_shown_page.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_messages.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/presentation/pairing_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/agon_item_arguments.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/sample_records.dart';
import 'support/random_shown_page.dart';

JsonObject _readShownPage(AppRoute route) {
  final AppDependencies dependencies = buildGalleryDependencies();
  final String message = addShownPage(
    message: 'explain this',
    route: route,
    dependencies: dependencies,
  );
  return decodeObject(jsonDecode(message.substring(message.indexOf('{'))));
}

void main() {
  test('test_read_user_words_property_gets_back_what_the_user_wrote', () {
    final Random random = seededRandom(90131);
    final AppDependencies dependencies = buildGalleryDependencies();

    for (int i = 0; i < propertyIterations; i += 1) {
      final String words = randomText(random);
      final String message = addRandomShownPage(random, words, dependencies);

      expect(readUserWords(message), words);
      expect(readUserWords(words), words);
    }
  });

  test('test_add_shown_page_property_every_section_is_named', () {
    final AppDependencies dependencies = buildGalleryDependencies();
    final Device thisDevice = dependencies.deviceRepository.currentDevice();
    for (final AppSection section in AppSection.values) {
      expect(
        describeShownPlace(SectionRoute(section), dependencies),
        section.label,
      );
      expect(
        describeShownPlace(AgonWorkRoute(section), dependencies),
        section.label,
      );
      expect(_readShownPage(SectionRoute(section)), <String, Object?>{
        'written_on': thisDevice.id.value,
        'workspace': describeOpenWorkspace(dependencies),
        'section': section.label,
      });
      expect(_readShownPage(AgonWorkRoute(section)), <String, Object?>{
        'written_on': thisDevice.id.value,
        'workspace': describeOpenWorkspace(dependencies),
        'section': section.label,
        'page': 'your draft',
      });
    }
  });

  test('test_add_shown_page_property_names_the_open_workspace', () async {
    final AppDependencies dependencies = buildGalleryDependencies();
    final WorkspaceRepository workspaces = dependencies.workspaceRepository;
    for (int i = 0; i < propertyIterations; i += 1) {
      final Workspace opened = await workspaces.createWorkspace(
        name: 'team-$i',
      );
      await workspaces.switchWorkspace(opened.id);

      final String message = addShownPage(
        message: 'what runs here?',
        route: const SectionRoute(AppSection.tasks),
        dependencies: dependencies,
      );

      expect(message, contains(opened.id.value));
      expect(message, contains(opened.name));
    }
  });

  test('test_add_shown_page_property_terminals_and_rules_name_their_page', () {
    final AppDependencies dependencies = buildGalleryDependencies();
    final Device thisDevice = dependencies.deviceRepository.currentDevice();

    for (final Device device in dependencies.deviceRepository.listDevices()) {
      final RunnerTerminalRoute route = RunnerTerminalRoute(device.id);
      expect(_readShownPage(route), <String, Object?>{
        'written_on': thisDevice.id.value,
        'workspace': describeOpenWorkspace(dependencies),
        'section': route.section.label,
        'page': 'terminal',
        'device_id': device.id.value,
      });
    }
    for (final ProjectId projectId in sampleProjectIds) {
      expect(
        _readShownPage(ProjectRulesRoute(projectId)),
        containsPair('page', 'rules'),
      );
    }
  });

  test('test_describe_shown_place_property_names_the_open_record', () {
    final AppDependencies dependencies = buildGalleryDependencies();

    for (final Task task in dependencies.taskRepository.listTasks()) {
      expect(
        describeShownPlace(TaskDetailRoute(task.id), dependencies),
        task.title,
      );
      final Iterable<Run> runs = dependencies.taskRepository.listRuns(task.id);
      for (final Run run in runs) {
        expect(
          describeShownPlace(TaskRunRoute(run.id), dependencies),
          task.title,
        );
      }
    }
  });

  test('test_describe_shown_place_property_names_each_page_of_a_project', () {
    final AppDependencies dependencies = buildGalleryDependencies();

    for (final ProjectId projectId in sampleProjectIds) {
      final Project project = dependencies.projectRepository.findProject(
        projectId,
      );
      final ProjectFilesRoute filesRoute = ProjectFilesRoute(
        projectId: projectId,
        repositoryAddress: 'github.com/acme/app',
      );
      final Map<AppRoute, String> placeByRoute = <AppRoute, String>{
        filesRoute: 'Files',
        ProjectRulesRoute(projectId): '${project.name} rules',
        ProjectRequirementsRoute(projectId: projectId):
            'the requirements of ${project.name}',
      };

      for (final MapEntry<AppRoute, String> entry in placeByRoute.entries) {
        expect(describeShownPlace(entry.key, dependencies), entry.value);
      }
      expect(
        _readShownPage(ProjectRequirementsRoute(projectId: projectId)),
        containsPair('guide', requirementsWorkGuide),
      );
    }
  });

  test('test_describe_shown_place_property_names_workflows_and_devices', () {
    final AppDependencies dependencies = buildGalleryDependencies();

    for (final Workflow workflow
        in dependencies.workflowRepository.listWorkflows()) {
      expect(
        describeShownPlace(WorkflowDetailRoute(workflow.id), dependencies),
        'the workflow ${workflow.name}',
      );
      expect(
        describeShownPlace(WorkflowChangeRoute(workflow.id), dependencies),
        workflow.name,
      );
    }
    for (final Device device in dependencies.deviceRepository.listDevices()) {
      expect(
        describeShownPlace(RunnerDetailRoute(device.id), dependencies),
        device.name,
      );
      expect(
        describeShownPlace(RunnerTerminalRoute(device.id), dependencies),
        'the terminal on ${device.name}',
      );
    }
  });

  test('test_describe_shown_place_property_names_each_pairing_page', () async {
    final AppDependencies dependencies = buildGalleryDependencies();
    const PairingApprovalRoute approvalRoute = PairingApprovalRoute();
    final String deviceName = dependencies.pairingRepository
        .findPendingRequest()!
        .deviceName;

    expect(
      describeShownPlace(const PairingCodeRoute(), dependencies),
      pairDeviceTitle,
    );
    expect(
      describeShownPlace(approvalRoute, dependencies),
      describePairingApproval(deviceName),
    );

    await dependencies.pairingRepository.rejectPairing();
    expect(
      describeShownPlace(approvalRoute, dependencies),
      approvalRoute.section.label,
    );
  });

  test(
    'test_describe_shown_place_property_a_missing_record_shows_its_section',
    () {
      final Random random = seededRandom(90132);
      final AppDependencies dependencies = buildGalleryDependencies();

      for (int i = 0; i < propertyIterations; i += 1) {
        final String missing = 'missing ${randomText(random)}';
        final List<AppRoute> routes = <AppRoute>[
          TaskDetailRoute(TaskId(missing)),
          TaskRunRoute(RunId(missing)),
          ProjectRoute(ProjectId(missing)),
          WorkflowDetailRoute(WorkflowId(missing)),
        ];
        for (final AppRoute route in routes) {
          expect(describeShownPlace(route, dependencies), route.section.label);
        }
      }
    },
  );
}
