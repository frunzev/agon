import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';

import '../../support/list_harness.dart';
import '../support/random_page_windows.dart';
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
