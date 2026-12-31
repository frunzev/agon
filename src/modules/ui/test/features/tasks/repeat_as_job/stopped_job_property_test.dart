import 'dart:math';

import 'package:agent_orchestration/features/tasks/confirm_work/api.dart';
import 'package:agent_orchestration/features/tasks/repeat_as_job/stopped_job.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_devices.dart';
import '../../../support/list_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/random_width_routes.dart';
import '../../../support/screens/refused_action_properties.dart';
import '../../../support/stopped_job_confirming.dart';
import 'jobs_scene.dart';

typedef _OpenedJob = ({AppDependencies dependencies, Task job, Device saver});

Future<_OpenedJob> _openSavedJob(
  WidgetTester tester,
  Random random, {
  required bool isSaverRevoked,
}) async {
  final Device saver = pickOne(random, galleryDevices.skip(1).toList());
  final Task job = randomJob(random, 0, savedBy: saver.id);
  final AppDependencies dependencies = withUnconfirmedJob(
    buildDependenciesWithJobs(<Task>[job]),
    job,
  );
  if (isSaverRevoked) {
    await dependencies.deviceRepository.revokeDevice(saver.id);
  }
  await openRouteAtRandomWidth(
    tester,
    random: random,
    sectionRoute: jobsRoute,
    openedRoute: JobDetailRoute(job.id),
    dependencies: dependencies,
  );
  return (dependencies: dependencies, job: job, saver: saver);
}

void main() {
  testWidgets('test_stopped_job_banner_property_shows_only_for_a_revoked_'
      'saver', (WidgetTester tester) async {
    final Random random = seededRandom(1830301);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool isSaverRevoked = random.nextBool();

      final _OpenedJob opened = await _openSavedJob(
        tester,
        random,
        isSaverRevoked: isSaverRevoked,
      );

      expect(
        find.text(describeStoppedJob(opened.saver)),
        isSaverRevoked ? findsOneWidget : findsNothing,
      );
      expect(
        find.text(continueJobLabel),
        isSaverRevoked ? findsOneWidget : findsNothing,
      );
    }
  });

  testWidgets('test_continue_job_property_confirms_the_same_job', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1830302);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedJob opened = await _openSavedJob(
        tester,
        random,
        isSaverRevoked: true,
      );

      await tapButtonLabelled(tester, continueJobLabel);
      final Task untouched = opened.dependencies.jobRepository.findJob(
        opened.job.id,
      );
      expect(untouched.savedBy, opened.saver.id);
      await tapButtonLabelled(tester, confirmItemLabel);

      final Task saved = opened.dependencies.jobRepository.findJob(
        opened.job.id,
      );
      expect(saved.savedBy, isNot(opened.saver.id));
      expect(saved.title, opened.job.title);
      expect(saved.details, opened.job.details);
      expect(saved.doer, opened.job.doer);
      expect(saved.schedule, opened.job.schedule);
      expect(find.text(continueJobLabel), findsNothing);
    }
  });
}
