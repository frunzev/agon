import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/run_summary.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/doer_text.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_devices.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_workflows.dart';
import '../../../support/random_inputs.dart';
import 'support/opened_random_run_pages.dart';
import 'support/task_run_screen_scenes.dart';

final DeviceNames _deviceNames = DeviceNames(galleryDevices);

String? _describeExpectedFailureTitle(Run run) {
  final RunFailure? failure = run.failure;
  if (failure == null) {
    return null;
  }
  final DeviceId? runner = failure.runner;
  if (runner == null) {
    return '${failure.stepName} failed';
  }
  final String runnerName = _deviceNames.describeDevice(runner);
  return '${failure.stepName} failed on $runnerName';
}

void main() {
  testWidgets(
    'test_task_run_screen_build_page_property_title_names_the_task',
    (WidgetTester tester) async {
      final Random random = seededRandom(115607);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final RunPageScene scene = await openRandomRunPage(tester, random);

        expect(find.text(scene.task.title), findsOneWidget);
      }
    },
  );

  testWidgets(
    'test_task_run_screen_build_page_property_summary_names_run_project_time',
    (WidgetTester tester) async {
      final Random random = seededRandom(115608);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final RunPageScene scene = await openRandomRunPage(tester, random);

        final String projectName = scene.dependencies.projectRepository
            .findProject(scene.task.projectId)
            .name;
        final String summary = describeRunSummary(
          run: scene.run,
          workflow: findWorkflowForDoer(scene.task.doer, galleryWorkflows),
          projectName: projectName,
          now: galleryNow,
        );
        expect(find.text(summary, findRichText: true), findsOneWidget);
      }
    },
  );

  testWidgets(
    'test_task_run_screen_build_page_property_failure_banner_only_on_failure',
    (WidgetTester tester) async {
      final Random random = seededRandom(115609);

      for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
        final RunPageScene scene = await openRandomRunPage(tester, random);

        final String? title = _describeExpectedFailureTitle(scene.run);
        if (title == null) {
          expect(
            find.textContaining(RegExp(r' failed( on |$)')),
            findsNothing,
          );
        } else {
          expect(find.text(title), findsOneWidget);
          expect(
            find.textContaining(
              capitalizeFirstLetter(scene.run.failure!.reason),
            ),
            findsOneWidget,
          );
        }
      }
    },
  );
}
