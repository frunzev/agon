import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_page_header.dart';
import 'package:agent_orchestration/features/tasks/run_task/task_run_screen.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_runs.dart';
import '../../../support/random_inputs.dart';
import '../../../support/recording_native_windows.dart';
import '../../../support/run_window_harness.dart';

const int _tapsPerWindow = 8;
const List<String> _waysOutOfTheRun = <String>[
  'Tasks',
  'Delete',
  openInNewWindowLabel,
  connectClaudeCodeLabel,
];

Future<AppNavigation> _pumpWindowFor(WidgetTester tester, Run run) {
  return pumpRunWindow(
    tester,
    runId: run.id,
    dependencies: removeApprovals(buildGalleryDependencies()),
    onTopSwitch: RecordingOnTopSwitch(),
  );
}

List<Finder> _listTappableControls(WidgetTester tester) {
  final List<Finder> controls = <Finder>[];
  for (final Element element in find.byType(AppButton).evaluate()) {
    controls.add(find.byWidget(element.widget));
  }
  for (final Element element in find.byType(AppIconButton).evaluate()) {
    controls.add(find.byWidget(element.widget));
  }
  for (final Element element in find.byType(BackLinkButton).evaluate()) {
    controls.add(find.byWidget(element.widget));
  }
  return controls;
}

void main() {
  testWidgets('test_run_window_screen_property_shows_no_way_out_of_the_run', (
    WidgetTester tester,
  ) async {
    for (final Run run in galleryRuns) {
      await _pumpWindowFor(tester, run);

      for (final String wayOut in _waysOutOfTheRun) {
        expect(find.text(wayOut), findsNothing, reason: run.id.value);
        expect(find.byTooltip(wayOut), findsNothing, reason: run.id.value);
      }
      expect(find.byType(TaskRunScreen), findsOneWidget);
    }
  });

  testWidgets('test_run_window_screen_property_every_tap_stays_on_the_run', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9301);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Run run = pickOne(random, galleryRuns);
      final AppNavigation navigation = await _pumpWindowFor(tester, run);

      for (int tap = 0; tap < _tapsPerWindow; tap += 1) {
        final Finder control = pickOne(random, _listTappableControls(tester));
        await tester.ensureVisible(control);
        await tester.tap(control);
        await pumpFrames(tester);

        expect(navigation.routes.first, TaskRunRoute(run.id));
        expect(
          navigation.currentRoute,
          anyOf(
            isA<TaskRunRoute>(),
            isA<ProjectFilesRoute>(),
            isA<RepositoryFileRoute>(),
          ),
        );
        expect(tester.takeException(), isNull, reason: run.id.value);
      }
    }
  });
}
