import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/files_page_parts.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/runner_settings_screen_checks.dart';

const String _designTitle = 'Files';
const String _designSummary = 'Read only';

String _randomLongText(Random random) {
  return randomHostileText(random) * (1 + random.nextInt(30));
}

void main() {
  test('test_build_files_page_header_property_keeps_the_design_title_and_'
      'summary', () {
    final Random random = seededRandom(100441);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PageHeader header = buildFilesPageHeader(
        backLabel: randomHostileText(random),
        runnerName: null,
        onBack: () {},
      );

      expect(header.title, _designTitle);
      expect(header.summary, hasLength(1));
      expect(header.summary.single.text, _designSummary);
      expect(header.summary.single.face, TextFace.body);
      expect(header.breadcrumb, isNull);
      expect(header.actions, isEmpty);
    }
  });

  test('test_build_files_page_header_property_names_the_computer', () {
    final Random random = seededRandom(100447);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String runnerName = randomHostileText(random);
      final PageHeader header = buildFilesPageHeader(
        backLabel: randomHostileText(random),
        runnerName: runnerName,
        onBack: () {},
      );

      expect(joinSegmentTexts(header.summary), 'Read only, from $runnerName');
      expect(header.summary.last.face, TextFace.monospace);
    }
  });

  test('test_build_files_page_header_property_back_link_names_the_'
      'page_before', () {
    final Random random = seededRandom(100442);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String backLabel = randomHostileText(random);
      int backs = 0;

      final PageHeader header = buildFilesPageHeader(
        backLabel: backLabel,
        runnerName: null,
        onBack: () => backs += 1,
      );
      header.backLink!.onPressed();

      expect(header.backLink!.label, backLabel);
      expect(backs, 1);
    }
  });

  testWidgets('test_build_files_page_header_property_renders_any_project_'
      'name', (WidgetTester tester) async {
    final Random random = seededRandom(100443);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String backLabel = 'p${_randomLongText(random)}';
      int backs = 0;

      await pumpAtRandomWidth(
        tester,
        random,
        buildFilesPageHeader(
          backLabel: backLabel,
          runnerName: null,
          onBack: () => backs += 1,
        ),
      );
      await tester.tap(find.text(backLabel));
      await tester.pump();

      expect(find.text(_designTitle), findsOneWidget);
      expect(backs, 1);
    }
  });

  testWidgets('test_files_problem_build_property_shows_the_exact_text', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100444);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String problem = 'x${_randomLongText(random)}';

      await pumpAtRandomWidth(tester, random, FilesProblem(text: problem));

      expect(find.text(problem), findsOneWidget);
    }
  });

  testWidgets('test_files_problem_build_property_reads_as_a_danger_alert', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100445);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String problem = _randomLongText(random);

      await pumpAtRandomWidth(tester, random, FilesProblem(text: problem));

      final StatusLabel label = tester.widget(find.byType(StatusLabel));
      expect(label.text, problem);
      expect(label.tone, StatusTone.danger);
      expect(label.icon, AppIconKind.alert);
    }
  });

  testWidgets('test_files_problem_build_property_stays_inside_the_window', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100446);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String problem = 'x${_randomLongText(random)}';

      final double width = await pumpAtRandomWidth(
        tester,
        random,
        FilesProblem(text: problem),
      );

      final Rect area = tester.getRect(find.text(problem));
      expect(area.left, greaterThanOrEqualTo(0));
      expect(area.right, lessThanOrEqualTo(width + 0.5));
    }
  });
}
