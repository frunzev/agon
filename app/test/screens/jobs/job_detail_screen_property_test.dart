import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/screens/jobs/job_detail_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../support/back_link_steps.dart';
import '../support/random_width_routes.dart';
import '../support/refused_action_properties.dart';

const SectionRoute _jobsRoute = SectionRoute(AppSection.jobs);

typedef _OpenedJob = ({
  AppDependencies dependencies,
  Task job,
  AppNavigation navigation,
});

Future<_OpenedJob> _openRandomJob(WidgetTester tester, Random random) async {
  final AppDependencies dependencies = buildGalleryDependencies();
  final Task job = pickOne(random, dependencies.jobRepository.listJobs());
  final AppNavigation navigation = await openRouteAtRandomWidth(
    tester,
    random: random,
    sectionRoute: _jobsRoute,
    openedRoute: JobDetailRoute(job.id),
    dependencies: dependencies,
  );
  return (dependencies: dependencies, job: job, navigation: navigation);
}

void main() {
  testWidgets('test_job_detail_screen_property_back_link_returns_to_jobs', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(116401);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedJob opened = await _openRandomJob(tester, random);

      await tapBackLink(tester);

      expect(opened.navigation.routes, const <AppRoute>[_jobsRoute]);
    }
  });

  testWidgets('test_job_detail_screen_property_opens_the_latest_run', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(116402);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedJob opened = await _openRandomJob(tester, random);
      final Run? latest = opened.dependencies.taskRepository
          .listRuns(opened.job.id)
          .firstOrNull;
      if (latest == null) {
        expect(find.text(openLastRunLabel), findsNothing);
        continue;
      }

      await tapButtonLabelled(tester, openLastRunLabel);

      expect(opened.navigation.currentRoute, TaskRunRoute(latest.id));
    }
  });
}
