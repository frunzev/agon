import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/project.dart';

import 'app_harness.dart';
import 'fake_task_work_links.dart';

AppDependencies buildGalleryDependenciesWithoutProjects() {
  final AppDependencies galleryBase = buildGalleryDependencies();
  return replaceRepositories(
    galleryBase,
    projectRepository: buildProjectRepositoryOver(
      galleryBase,
      const <Project>[],
    ),
  );
}
