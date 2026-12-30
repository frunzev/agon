import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../features/main_window/menu/route_record_samples.dart';
import '../../features/projects/browse_files/file_property_inputs.dart';
import '../../support/fakes.dart';
import '../../support/random_inputs.dart';

const int _choicesPerPart = 2;

RepositoryFileRoute _randomFileRoute(Random random) {
  final int projectNumber = random.nextInt(_choicesPerPart);
  final int repositoryNumber = random.nextInt(_choicesPerPart);
  final int branchNumber = random.nextInt(_choicesPerPart);
  return RepositoryFileRoute(
    filesRoute: ProjectFilesRoute(
      projectId: ProjectId('project-$projectNumber'),
      repositoryAddress: 'github.com/acme/app-$repositoryNumber',
    ),
    source: randomFilesFromRunner(random),
    branch: 'branch-$branchNumber',
    path: randomFilePath(random),
  );
}

void main() {
  test('test_page_key_property_files_of_one_branch_share_a_page', () {
    final Random random = seededRandom(5311204);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RepositoryFileRoute first = _randomFileRoute(random);
      final RepositoryFileRoute second = _randomFileRoute(random);
      final bool isSameBranch =
          first.filesRoute == second.filesRoute &&
          first.branch == second.branch;

      expect(first.pageKey == second.pageKey, isSameBranch);
    }
  });

  test('test_page_key_property_other_routes_have_a_page_each', () {
    final Random random = seededRandom(5311205);
    final AppDependencies dependencies = buildGalleryDependencies();

    for (int i = 0; i < propertyIterations; i += 1) {
      final RepositoryFileRoute fileRoute = _randomFileRoute(random);
      final List<AppRoute> routes = <AppRoute>[
        ...listPagesWithoutRecords(random),
        sampleRecordRoute(random, dependencies).route,
        fileRoute.filesRoute,
        fileRoute,
      ];
      final AppRoute first = pickOne(random, routes);
      final AppRoute second = pickOne(random, routes);

      expect(first.pageKey == second.pageKey, first == second);
    }
  });
}
