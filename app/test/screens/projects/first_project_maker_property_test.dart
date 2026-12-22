import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/folder_picker.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/data/rules/local_folder_address.dart';
import 'package:agent_orchestration/screens/projects/first_project_maker.dart';
import 'package:agent_orchestration/screens/projects/first_project_name.dart';

import '../../support/app_harness.dart';
import '../../support/fake_task_work_links.dart';
import '../../support/fixed_folder_picker.dart';
import '../../support/random_inputs.dart';

const int _largestTakenCount = 6;

final class _RecordedFolderCheck {
  _RecordedFolderCheck(this.takenFolderNames);

  final Set<String> takenFolderNames;
  final List<String> askedParents = <String>[];

  bool isTaken({required String parent, required String name}) {
    askedParents.add(parent);
    return takenFolderNames.contains(name);
  }
}

List<String> _randomCandidateNames(Random random) {
  final List<String> candidates = <String>[firstProjectName];
  for (int copyNumber = 2; copyNumber < _largestTakenCount; copyNumber += 1) {
    candidates.add('$firstProjectName-$copyNumber');
  }
  final List<String> picked = <String>[];
  for (final String candidate in candidates) {
    if (random.nextBool()) {
      picked.add(candidate);
    }
  }
  return picked;
}

WorkspaceId _findOtherWorkspaceId(AppDependencies dependencies) {
  final WorkspaceId currentId = dependencies.workspaceRepository
      .currentWorkspace()
      .id;
  for (final Workspace workspace
      in dependencies.workspaceRepository.listWorkspaces()) {
    if (workspace.id != currentId) {
      return workspace.id;
    }
  }
  throw StateError('The gallery has only one workspace');
}

AppDependencies _buildDependencies(List<String> otherProjectNames) {
  final AppDependencies gallery = buildGalleryDependencies();
  final WorkspaceId otherWorkspaceId = _findOtherWorkspaceId(gallery);
  final List<Project> projects = <Project>[];
  for (int i = 0; i < otherProjectNames.length; i += 1) {
    projects.add(
      Project(
        id: ProjectId('other-project-$i'),
        workspaceId: otherWorkspaceId,
        name: otherProjectNames[i],
        repositories: const <Repository>[],
        approvalPolicy: null,
      ),
    );
  }
  return replaceRepositories(
    gallery,
    projectRepository: buildProjectRepositoryOver(gallery, projects),
  );
}

FirstProjectMaker _buildMaker(
  AppDependencies dependencies, {
  required FolderPicker? folderPicker,
  required _RecordedFolderCheck folderCheck,
}) {
  return FirstProjectMaker(
    projectRepository: dependencies.projectRepository,
    workspaceRepository: dependencies.workspaceRepository,
    deviceRepository: dependencies.deviceRepository,
    folderPicker: folderPicker,
    isFolderNameTaken: folderCheck.isTaken,
  );
}

List<Project> _listCurrentProjects(AppDependencies dependencies) {
  return dependencies.projectRepository.listProjects(
    dependencies.workspaceRepository.currentWorkspace().id,
  );
}

FolderPicker? _randomFolderPicker(Random random) {
  if (random.nextBool()) {
    return null;
  }
  return FixedFolderPicker(null);
}

typedef _MakerInputs = ({
  List<String> otherNames,
  AppDependencies dependencies,
  _RecordedFolderCheck folderCheck,
});

_MakerInputs _randomMakerInputs(Random random) {
  final List<String> otherNames = _randomCandidateNames(random);
  final AppDependencies dependencies = _buildDependencies(otherNames);
  final _RecordedFolderCheck folderCheck = _RecordedFolderCheck(
    _randomCandidateNames(random).toSet(),
  );
  return (
    otherNames: otherNames,
    dependencies: dependencies,
    folderCheck: folderCheck,
  );
}

void main() {
  test('test_make_first_project_property_phone_project_has_no_repo', () async {
    final Random random = seededRandom(52001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _MakerInputs inputs = _randomMakerInputs(random);

      final Project made = await _buildMaker(
        inputs.dependencies,
        folderPicker: null,
        folderCheck: inputs.folderCheck,
      ).makeFirstProject();

      expect(made.repositories, isEmpty);
      expect(inputs.otherNames.contains(made.name), isFalse);
      expect(inputs.folderCheck.askedParents, isEmpty);
      expect(
        made.workspaceId,
        inputs.dependencies.workspaceRepository.currentWorkspace().id,
      );
    }
  });

  test(
    'test_make_first_project_property_computer_project_owns_new_folder',
    () async {
      final Random random = seededRandom(52002);

      for (int i = 0; i < propertyIterations; i += 1) {
        final _MakerInputs inputs = _randomMakerInputs(random);
        final FixedFolderPicker folderPicker = FixedFolderPicker(null);

        final Project made = await _buildMaker(
          inputs.dependencies,
          folderPicker: folderPicker,
          folderCheck: inputs.folderCheck,
        ).makeFirstProject();

        final LocalFolderAddress folder = parseLocalFolderAddress(
          made.repositories.single.address,
        )!;
        expect(folder.path, '$fixedNewProjectsFolder/${made.name}');
        expect(
          folder.deviceId,
          inputs.dependencies.deviceRepository.currentDevice().id,
        );
        expect(inputs.otherNames.contains(made.name), isFalse);
        expect(
          inputs.folderCheck.takenFolderNames.contains(made.name),
          isFalse,
        );
        expect(folderPicker.prepareCount, 1);
        expect(folderPicker.chooseCount, 0);
        expect(inputs.folderCheck.askedParents.toSet(), <String>{
          fixedNewProjectsFolder,
        });
      }
    },
  );

  test('test_make_first_project_property_adds_exactly_one_project', () async {
    final Random random = seededRandom(52003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = _buildDependencies(
        _randomCandidateNames(random),
      );
      final WorkspaceId otherWorkspaceId = _findOtherWorkspaceId(dependencies);
      final List<Project> otherBefore = dependencies.projectRepository
          .listProjects(otherWorkspaceId);

      final Project made = await _buildMaker(
        dependencies,
        folderPicker: _randomFolderPicker(random),
        folderCheck: _RecordedFolderCheck(
          _randomCandidateNames(random).toSet(),
        ),
      ).makeFirstProject();

      final List<Project> current = _listCurrentProjects(dependencies);
      expect(current.map((Project project) => project.id), <ProjectId>[
        made.id,
      ]);
      expect(
        dependencies.projectRepository.listProjects(otherWorkspaceId),
        otherBefore,
      );
    }
  });

  test(
    'test_make_first_project_property_refused_folder_adds_nothing',
    () async {
      final Random random = seededRandom(52004);

      for (int i = 0; i < propertyIterations; i += 1) {
        final AppDependencies dependencies = _buildDependencies(
          const <String>[],
        );
        await dependencies.deviceRepository.createLocalFolder(
          parent: fixedNewProjectsFolder,
          name: firstProjectName,
        );
        final _RecordedFolderCheck folderCheck = _RecordedFolderCheck(<String>{
          if (random.nextBool()) randomWordPhrase(random),
        });

        await expectLater(
          _buildMaker(
            dependencies,
            folderPicker: FixedFolderPicker(null),
            folderCheck: folderCheck,
          ).makeFirstProject(),
          throwsA(isA<PeopleFacingRefusal>()),
        );

        expect(_listCurrentProjects(dependencies), isEmpty);
      }
    },
  );
}
