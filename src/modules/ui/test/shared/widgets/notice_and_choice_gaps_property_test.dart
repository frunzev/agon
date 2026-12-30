import 'dart:math';

import 'package:agent_orchestration/features/agents/choose_agent/check_choice_list_field.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/random_width_pages.dart';

const double _gapAboveBannerButtons = 12;
const double _gapAboveChoiceProblem = 4;
const String _words = 'The app server does not answer';

void main() {
  testWidgets('test_notice_banner_property_buttons_keep_a_gap_to_the_words', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270311);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpAtRandomWidth(
        tester,
        random,
        child: NoticeBanner(
          tone: pickOne(random, BannerTone.values),
          icon: AppIconKind.alert,
          title: 'Not connected',
          body: const <Widget>[Text(_words)],
          actions: <Widget>[
            AppButton.secondary(label: 'Try again', onPressed: () {}),
          ],
        ),
      );

      final double wordsEnd = tester.getRect(find.text(_words)).bottom;
      final double buttonStart = tester.getRect(find.byType(AppButton)).top;
      expect(buttonStart - wordsEnd, _gapAboveBannerButtons);
    }
  });

  testWidgets('test_check_choice_list_field_property_problem_stands_close_to_'
      'the_choice', (WidgetTester tester) async {
    final Random random = seededRandom(270312);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpAtRandomWidth(
        tester,
        random,
        child: CheckChoiceListField<int>(
          options: const <CheckChoiceOption<int>>[
            CheckChoiceOption<int>(
              value: 1,
              title: 'air-laptop',
              detail: _words,
              problem: 'No room left',
            ),
          ],
          selected: <int>{if (random.nextBool()) 1},
          onToggled: (int _) {},
        ),
      );

      final double detailEnd = tester.getRect(find.text(_words)).bottom;
      final double problemStart = tester.getRect(find.byType(StatusLabel)).top;
      expect(problemStart - detailEnd, _gapAboveChoiceProblem);
    }
  });
}
