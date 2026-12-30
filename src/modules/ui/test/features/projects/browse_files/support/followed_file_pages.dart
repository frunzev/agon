import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/repository_file_screen.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../files_screen_pumps.dart';
import '../files_screen_repositories.dart';
import '../files_screen_scenarios.dart';
import '../repository_file_screen_steps.dart';

typedef FollowedFilePage = ({
  FilesScreenScenario scenario,
  ScreenFileRepository files,
  AppNavigation navigation,
});

class _FollowingFileScreen extends StatelessWidget {
  const _FollowingFileScreen({required this.page, super.key});

  final FollowedFilePage page;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: page.navigation,
      builder: _buildCurrentFile,
    );
  }

  Widget _buildCurrentFile(BuildContext context, Widget? _) {
    return RepositoryFileScreen(
      route: page.navigation.currentRoute as RepositoryFileRoute,
      projectRepository: FixedProjectRepository(page.scenario.project),
      fileRepository: page.files,
      navigation: page.navigation,
    );
  }
}

Future<FollowedFilePage> openFollowedFilePage(
  WidgetTester tester,
  Random random, {
  required Size size,
}) async {
  final (FilesScreenScenario scenario, RepositoryFileRoute route) =
      randomFilePage(random);
  final FollowedFilePage page = (
    scenario: scenario,
    files: scenario.buildFileRepository(),
    navigation: navigationToFilePage(scenario, route),
  );
  await pumpFilesScreen(
    tester,
    size: size,
    screen: _FollowingFileScreen(key: UniqueKey(), page: page),
  );
  return page;
}

Future<String> openOtherRandomFile(
  WidgetTester tester,
  Random random,
  FollowedFilePage page,
) async {
  final String path = randomFileRoute(random, page.scenario).path;
  openFileFromTree(tester, page.navigation, path);
  await tester.pump();
  return path;
}
