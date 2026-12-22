import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../../../support/app_harness.dart';
import '../../../support/fake_task_work_links.dart';
import '../../../support/fixed_folder_picker.dart';

final class NewProjectPage {
  const NewProjectPage({required this.dependencies, required this.picker});

  final AppDependencies dependencies;
  final FixedFolderPicker picker;

  List<Project> listCreatedProjects() {
    return dependencies.projectRepository.listProjects(
      GalleryWorkspaceIds.acme,
    );
  }
}

Future<NewProjectPage> pumpNewProjectPage(
  WidgetTester tester, {
  required String? chosenPath,
}) async {
  final FixedFolderPicker picker = FixedFolderPicker(chosenPath);
  final AppDependencies galleryBase = buildGalleryDependencies();
  final AppDependencies dependencies = replaceRepositories(
    galleryBase,
    projectRepository: buildProjectRepositoryOver(
      galleryBase,
      const <Project>[],
    ),
    folderPicker: picker,
  );
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: const NewProjectRoute(),
    dependencies: dependencies,
  );
  return NewProjectPage(dependencies: dependencies, picker: picker);
}
