import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/pair_again_page.dart';
import 'package:agent_orchestration/shared/data/repository/device_to_pair_again.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/theme/page_metrics.dart';
import 'package:flutter/painting.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_windows.dart';
import 'support/failing_startup_gate.dart';
import 'support/pending_app_starts.dart';

const int _seed = 270101;

void main() {
  testWidgets(
    'test_startup_choice_page_property_starts_where_every_page_starts',
    (WidgetTester tester) async {
      final Random random = seededRandom(_seed);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final Size windowSize = randomPhoneOrDesktopWindowSize(random);
        await pumpGateFailingWith(
          tester,
          size: windowSize,
          starts: PendingAppStarts(),
          problem: DeviceToPairAgain(randomWordPhrase(random)),
        );

        final EdgeInsets padding = pagePaddingFor(
          LayoutSize.forWidth(windowSize.width),
        );
        final Offset titlePlace = tester.getTopLeft(find.text(pairAgainTitle));
        expect(
          titlePlace,
          padding.topLeft + const Offset(0, AppSpacing.space7),
          reason: 'window $windowSize',
        );
      }
    },
  );
}
