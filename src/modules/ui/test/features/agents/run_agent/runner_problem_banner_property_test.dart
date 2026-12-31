import 'dart:math';

import 'package:agent_orchestration/features/agents/run_agent/runner_problem_banner.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/runner_settings_screen_checks.dart';

const String _repairLabel = 'Repair it';

void main() {
  test('test_runner_problem_banner_constructor_property_keeps_fields', () {
    final Random random = seededRandom(108201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String problem = randomHostileText(random);
      final Widget? repair = random.nextBool()
          ? const Text(_repairLabel)
          : null;
      final Key key = ValueKey<int>(i);

      final RunnerProblemBanner banner = RunnerProblemBanner(
        problem: problem,
        repair: repair,
        key: key,
      );

      expect(banner.problem, problem);
      expect(banner.repair, same(repair));
      expect(banner.key, key);
    }
  });

  test(
    'test_runner_problem_banner_constructor_property_keeps_hostile_text',
    () {
      for (final String hostile in <String>[
        '',
        ' ',
        '\n',
        '\u200b',
        'e\u0301',
      ]) {
        final RunnerProblemBanner banner = RunnerProblemBanner(
          problem: hostile,
          repair: null,
        );

        expect(banner.problem.codeUnits, hostile.codeUnits);
      }
    },
  );

  test('test_runner_problem_banner_constructor_property_no_repair_stays', () {
    final Random random = seededRandom(108204);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RunnerProblemBanner banner = RunnerProblemBanner(
        problem: randomHostileText(random),
        repair: null,
      );

      expect(banner.repair, isNull);
      expect(banner.key, isNull);
    }
  });

  testWidgets('test_runner_problem_banner_build_property_title_is_above', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(108205);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String problem = 'Sandbox problem $i ${randomWordPhrase(random)}';
      await pumpAtRandomWidth(
        tester,
        random,
        RunnerProblemBanner(
          problem: problem,
          repair: const Text(_repairLabel),
        ),
      );

      final Rect title = tester.getRect(find.text(runnerProblemTitle));
      final Rect shownProblem = tester.getRect(find.text(problem));
      final Rect button = tester.getRect(find.text(_repairLabel));
      expect(title.bottom, lessThanOrEqualTo(shownProblem.top));
      expect(shownProblem.bottom, lessThanOrEqualTo(button.top));
    }
  });

  testWidgets('test_runner_problem_banner_build_property_shows_the_problem', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(108202);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String problem = '${randomHostileText(random)} $i';
      await pumpAtRandomWidth(
        tester,
        random,
        RunnerProblemBanner(problem: problem, repair: null),
      );

      final List<String> shownTexts = readShownTexts(
        tester,
        find.byType(RunnerProblemBanner),
      );
      expect(shownTexts.first, runnerProblemTitle);
      expect(shownTexts, contains(problem));
      final NoticeBanner notice = tester.widget(find.byType(NoticeBanner));
      expect(notice.tone, BannerTone.attention);
    }
  });

  testWidgets('test_runner_problem_banner_build_property_repair_is_optional', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(108203);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool canRepair = random.nextBool();
      int repairCount = 0;
      await pumpAtRandomWidth(
        tester,
        random,
        RunnerProblemBanner(
          problem: randomHostileText(random),
          repair: canRepair
              ? AppButton.secondary(
                  label: _repairLabel,
                  onPressed: () => repairCount += 1,
                )
              : null,
        ),
      );

      final Finder button = find.widgetWithText(AppButton, _repairLabel);
      expect(button, canRepair ? findsOneWidget : findsNothing);
      if (canRepair) {
        await tester.tap(button);
        await tester.pump();
      }
      expect(repairCount, canRepair ? 1 : 0);
    }
  });
}
