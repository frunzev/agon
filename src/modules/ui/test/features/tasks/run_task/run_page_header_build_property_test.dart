import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/run_page_header.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_retry_button.dart';
import 'package:agent_orchestration/features/tasks/shared/open_files_button.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/random_run_page_openings.dart';
import 'support/run_page_header_pages.dart';

PageHeader _readHeader(WidgetTester tester) {
  return tester.widget(
    find.descendant(
      of: find.byType(RunPageHeader),
      matching: find.byType(PageHeader),
    ),
  );
}

String _describeProject(RunPageCase page) {
  return page.dependencies.projectRepository
      .findProject(page.task.projectId)
      .name;
}

void main() {
  testWidgets('test_run_page_header_build_property_titles_the_task', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141501);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedRunPage opened = await openRandomRunPageInMainWindow(
        tester,
        random,
      );
      expect(tester.takeException(), isNull);

      final PageHeader header = _readHeader(tester);
      final String summary = joinSegmentTexts(header.summary);
      expect(header.title, opened.page.task.title);
      expect(header.status, isA<StatusLabel>());
      expect(summary, contains('#${opened.page.run.number}'));
      expect(summary, contains(_describeProject(opened.page)));
    }
  });

  testWidgets('test_run_page_header_build_property_retry_only_after_a_stop', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141502);
    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final OpenedRunPage opened = await openRandomRunPageInMainWindow(
        tester,
        random,
      );
      final Run run = opened.page.run;
      final bool isStopped = !isRunActive(run) && run.status != RunStatus.done;

      expect(
        find.text(retryRunLabel),
        isStopped ? findsOneWidget : findsNothing,
        reason: run.status.name,
      );
      expect(find.byTooltip(openFilesLabel), findsOneWidget);
    }
  });

  testWidgets('test_run_window_header_build_property_titles_the_task', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141503);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunPageCase page = await openRandomRunPageInRunWindow(
        tester,
        random,
      );
      expect(tester.takeException(), isNull);

      final RunWindowHeader header = tester.widget(
        find.byType(RunWindowHeader),
      );
      expect(header.title, page.task.title);
      expect(find.byType(RunPageHeader), findsNothing);
      expect(find.byTooltip(openFilesLabel), findsOneWidget);
    }
  });
}
