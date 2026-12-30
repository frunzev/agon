import 'dart:math';

import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../files_screen_pumps.dart';
import '../files_screen_repositories.dart';
import '../files_screen_scenarios.dart';
import '../project_files_screen_steps.dart';

typedef PickFilesScenario = FilesScreenScenario Function(Random random);

typedef OpenedFilesScreen = ({
  FilesScreenScenario scenario,
  AppNavigation navigation,
  ScreenFileRepository files,
});

Future<OpenedFilesScreen> openRandomFilesScreen(
  WidgetTester tester,
  Random random,
  PickFilesScenario pickScenario,
) async {
  final FilesScreenScenario scenario = pickScenario(random);
  final (
    AppNavigation navigation,
    ScreenFileRepository files,
  ) = await openProjectFiles(
    tester,
    scenario: scenario,
    size: randomScreenSize(random),
  );
  return (scenario: scenario, navigation: navigation, files: files);
}
