import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/gallery/gallery_workspaces.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../../../support/app_harness.dart';
import '../../../support/list_harness.dart';
import '../../../support/random_inputs.dart';
import '../project_screen_inputs.dart';

typedef RepositoryChangePage = ({
  Project project,
  ProjectRepository repository,
});

Future<RepositoryChangePage> pumpRepositoryChangePage(
  WidgetTester tester,
  Random random, {
  required String? refusalMessage,
}) async {
  final Project galleryProject = pickOne(random, galleryProjects);
  final List<Repository> repositories = randomScreenRepositories(random);
  final AppDependencies base = buildDependenciesWithRepositories(
    projectId: galleryProject.id,
    repositories: repositories,
  );
  final ProjectRepository repository = refusalMessage == null
      ? base.projectRepository
      : RefusingRepositoryChanges(
          stored: base.projectRepository,
          message: refusalMessage,
        );

  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: randomProjectPageSize(random),
    route: ProjectRoute(galleryProject.id),
    dependencies: replaceRepositories(base, projectRepository: repository),
  );
  return (
    project: galleryProject.withRepositories(repositories),
    repository: repository,
  );
}
