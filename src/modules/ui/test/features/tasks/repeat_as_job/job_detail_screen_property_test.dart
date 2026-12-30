import 'dart:math';

import 'package:agent_orchestration/features/tasks/repeat_as_job/job_detail_screen.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_tasks.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/back_link_steps.dart';
import '../../../support/screens/random_width_routes.dart';
import '../../../support/screens/refused_action_properties.dart';
import '../run_task/support/task_run_screen_scenes.dart';

const SectionRoute _jobsRoute = SectionRoute(AppSection.jobs);

typedef _OpenedJob = ({
  AppDependencies dependencies,
  Task job,
  AppNavigation navigation,
});

AppDependencies _buildDependenciesWithStartedJob(Random random, Task job) {
  final RunPageScene scene = buildRunPageScene(
    run: randomRunOfTask(random, task: job),
    openSteps: const <OpenPersonStep>[],
    approvals: const <ApprovalRequest>[],
  );
  return scene.dependencies;
}

Future<_OpenedJob> _openRandomJob(WidgetTester tester, Random random) async {
  final Task job = pickOne(random, galleryJobs);
  final AppDependencies dependencies = random.nextBool()
      ? _buildDependenciesWithStartedJob(random, job)
      : buildGalleryDependencies();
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
