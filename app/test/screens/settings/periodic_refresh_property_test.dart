import 'dart:math';

import 'package:agent_orchestration/screens/settings/periodic_refresh.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';

const int _longestWaitInSeconds = 60;

void main() {
  testWidgets('test_build_property_refreshes_only_while_shown', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(551201);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      int refreshCount = 0;
      final Duration shownTime = Duration(
        seconds: random.nextInt(_longestWaitInSeconds),
      );
      await tester.pumpWidget(
        PeriodicRefresh(
          key: UniqueKey(),
          onRefresh: () => refreshCount += 1,
          child: const SizedBox.shrink(),
        ),
      );

      await tester.pump(shownTime);
      final int refreshesWhileShown =
          shownTime.inSeconds ~/ refreshInterval.inSeconds;
      expect(refreshCount, refreshesWhileShown);

      await tester.pumpWidget(const SizedBox.shrink());
      await tester.pump(shownTime);
      expect(refreshCount, refreshesWhileShown);
    }
  });
}
