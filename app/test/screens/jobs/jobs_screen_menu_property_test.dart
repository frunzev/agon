import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/screens/jobs/jobs_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';

import '../../support/item_menus.dart';
import '../../support/list_harness.dart';
import '../../support/random_inputs.dart';
import '../support/random_page_windows.dart';
import '../support/row_menu_checks.dart';
import 'jobs_scene.dart';

const List<String> _jobLabels = <String>['Edit', 'Delete'];
const String _confirmDeleteLabel = 'Delete job';
const int _mostJobs = 5;

typedef _JobsPage = ({AppDependencies dependencies, AppNavigation navigation});

Future<_JobsPage> _openJobs(WidgetTester tester, Random random) async {
  final int jobCount = 1 + random.nextInt(_mostJobs);
  final AppDependencies dependencies = buildDependenciesWithJobs(<Task>[
    for (int index = 0; index < jobCount; index += 1) randomJob(random, index),
  ]);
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

List<TaskId> _listJobIds(AppDependencies dependencies) {
  return <TaskId>[
    for (final Task job in dependencies.jobRepository.listJobs()) job.id,
  ];
}

Finder _findJobTitle(Task job) {
  return find.descendant(
    of: find.byType(JobsScreen),
    matching: find.text(job.title),
  );
}

void main() {
  testWidgets('test_jobs_screen_list_job_actions_property_every_job_offers_'
      'edit_then_delete', (WidgetTester tester) async {
    final Random random = seededRandom(97201);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _JobsPage page = await _openJobs(tester, random);

      for (final Task job in page.dependencies.jobRepository.listJobs()) {
        final ListRowData row = findListedRow(
          tester,
          screen: find.byType(JobsScreen),
          key: ValueKey<TaskId>(job.id),
        );
        expect(readActionLabels(row), _jobLabels);
      }
    }
  });

  testWidgets('test_jobs_screen_list_job_actions_property_edit_opens_the_'
      'clicked_job', (WidgetTester tester) async {
    final Random random = seededRandom(97202);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _JobsPage page = await _openJobs(tester, random);
      final List<Task> jobs = page.dependencies.jobRepository.listJobs();
      final Task job = pickOne(random, jobs);

      await rightClick(tester, _findJobTitle(job));
      expect(readMenuLabels(), _jobLabels);
      await chooseMenuEntry(tester, 'Edit');

      expect(page.navigation.routes, <AppRoute>[
        jobsRoute,
        EditJobRoute(job.id),
      ]);
    }
  });

  testWidgets('test_jobs_screen_list_job_actions_property_delete_confirms_'
      'before_removing_only_that_job', (WidgetTester tester) async {
    final Random random = seededRandom(97203);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _JobsPage page = await _openJobs(tester, random);
      final List<Task> jobs = page.dependencies.jobRepository.listJobs();
      final Task job = pickOne(random, jobs);

      await expectMenuDeletionConfirmedFirst<TaskId>(
        tester,
        rowTarget: _findJobTitle(job),
        confirmationTitle: 'Delete "${job.title}"?',
        confirmLabel: _confirmDeleteLabel,
        listIds: () => _listJobIds(page.dependencies),
        deletedId: job.id,
        navigation: page.navigation,
      );
    }
  });
}
