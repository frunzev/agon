import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/set_up_again_button.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/shared/data/repository/device_to_pair_again.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/painting.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';
import 'support/failing_startup_gate.dart';
import 'support/pending_app_starts.dart';

const double _roundingAllowance = 0.5;
const double _phoneOnItsSideHeight = 320;
const double _largestExtraTextScale = 2;
const int _mostSentences = 40;

typedef _ShownChoices = ({Rect first, Rect second});

Future<_ShownChoices> _pumpChoices(
  WidgetTester tester,
  Random random, {
  required double least,
  required double most,
}) async {
  await pumpGateFailingWith(
    tester,
    size: Size(randomWidth(random, least: least, most: most), phoneHeight),
    starts: PendingAppStarts(),
    problem: DeviceToPairAgain(randomWordPhrase(random)),
  );
  return (
    first: tester.getRect(
      find.widgetWithText(AppButton, enterPairingCodeLabel),
    ),
    second: tester.getRect(find.widgetWithText(AppButton, retryStartupLabel)),
  );
}

String _randomLongProblem(Random random) {
  return List<String>.generate(
    1 + random.nextInt(_mostSentences),
    (int _) => randomWordPhrase(random),
  ).join('. ');
}

void main() {
  testWidgets('test_startup_choices_property_share_one_column_on_phones', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270201);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ShownChoices shown = await _pumpChoices(
        tester,
        random,
        least: narrowestWidth,
        most: LayoutSize.mediumMinimumWidth - 1,
      );

      expect(
        shown.first.top - shown.second.bottom,
        closeTo(AppSpacing.space2, _roundingAllowance),
      );
      expect(shown.first.left, closeTo(shown.second.left, _roundingAllowance));
      expect(
        shown.first.width,
        closeTo(shown.second.width, _roundingAllowance),
      );
    }
  });

  testWidgets('test_startup_choices_property_share_one_row_on_computers', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270202);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ShownChoices shown = await _pumpChoices(
        tester,
        random,
        least: LayoutSize.mediumMinimumWidth,
        most: widestWidth,
      );

      expect(shown.first.top, closeTo(shown.second.top, _roundingAllowance));
      expect(
        shown.second.left - shown.first.right,
        closeTo(AppSpacing.space2, _roundingAllowance),
      );
    }
  });

  testWidgets('test_startup_choices_property_are_reachable_in_every_window', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270203);
    addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double textScale =
          1 + random.nextDouble() * _largestExtraTextScale;
      tester.platformDispatcher.textScaleFactorTestValue = textScale;
      final double width = randomWidth(
        random,
        least: narrowestWidth,
        most: widestWidth,
      );
      final double height = randomWidth(
        random,
        least: _phoneOnItsSideHeight,
        most: phoneHeight,
      );
      final PendingAppStarts starts = PendingAppStarts();
      await pumpGateFailingWith(
        tester,
        size: Size(width, height),
        starts: starts,
        problem: PeopleFacingRefusal(_randomLongProblem(random)),
      );

      final Finder retry = find.text(retryStartupLabel);
      await tester.ensureVisible(retry);
      await tester.tap(retry);

      expect(tester.takeException(), isNull);
      expect(starts.appStarts, hasLength(2));
    }
  });
}
