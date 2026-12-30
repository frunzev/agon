import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/list_harness.dart';
import '../../../support/screens/random_page_windows.dart';
import 'jobs_scene.dart';

typedef JobsPage = ({AppDependencies dependencies, AppNavigation navigation});

Future<JobsPage> pumpJobsPage(
  WidgetTester tester, {
  required Random random,
  required List<Task> jobs,
}) async {
  final AppDependencies dependencies = buildDependenciesWithJobs(jobs);
  final AppNavigation navigation = AppNavigation(initialRoute: jobsRoute);
  await pumpPageInRandomWindow(
    tester,
    random: random,
    page: buildJobsScreen(
      dependencies: dependencies,
      clock: dependencies.clock,
      navigation: navigation,
    ),
  );
  return (dependencies: dependencies, navigation: navigation);
}
