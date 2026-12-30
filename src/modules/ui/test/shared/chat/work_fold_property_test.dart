import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/reading_position_physics.dart';
import 'package:agent_orchestration/features/tasks/run_task/tool_step_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/tool_text_block.dart';
import 'package:agent_orchestration/shared/chat/work_fold.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

LogLine _randomLine(Random random) {
  return LogLine(
    at: DateTime.utc(2026, 11, 8),
    stepName: 'build',
    text: randomWordPhrase(random),
    isError: random.nextBool(),
    toolActivity: null,
  );
}

void main() {
  testWidgets('test_work_fold_property_every_tap_flips_the_lines', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1142021);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool startsOpen = random.nextBool();
      final String title = 'Work $i';
      const List<Widget> lines = <Widget>[Text('one line')];
      await tester.pumpWidget(const SizedBox.shrink());
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: startsOpen
            ? WorkFold.open(title: title, lines: lines)
            : WorkFold.closed(title: title, lines: lines),
      );

      bool isOpen = startsOpen;
      for (int tap = 0; tap < 1 + random.nextInt(4); tap += 1) {
        expect(find.text('one line'), isOpen ? findsOneWidget : findsNothing);
        await tester.tap(find.text(title));
        await tester.pump();
        isOpen = !isOpen;
      }
      expect(find.text('one line'), isOpen ? findsOneWidget : findsNothing);
    }
  });

  testWidgets('test_tool_step_view_property_details_open_and_close', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1142022);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final LogLine line = _randomLine(random);
      final List<String> details = <String>[
        for (int index = 0; index < 1 + random.nextInt(3); index += 1)
          'detail $index',
      ];
      await tester.pumpWidget(const SizedBox.shrink());
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: ToolStepView(line: line, details: details),
      );

      expect(find.byType(ToolTextBlock), findsNothing);
      await tester.tap(find.text(line.text));
      await tester.pump();
      expect(find.byType(ToolTextBlock), findsNWidgets(details.length));
      await tester.tap(find.text(line.text));
      await tester.pump();
      expect(find.byType(ToolTextBlock), findsNothing);
    }
  });

  testWidgets('test_reading_position_physics_property_older_text_stays_put', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1142023);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScrollController controller = ScrollController();
      final double grownBy = 1 + random.nextInt(500).toDouble();
      final bool hasScrolledUp = random.nextBool();
      await _pumpGrowingChat(tester, controller: controller, newHeight: 0);
      if (hasScrolledUp) {
        controller.jumpTo(100 + random.nextInt(500).toDouble());
        await tester.pump();
      }
      final double positionBefore = controller.offset;

      await _pumpGrowingChat(
        tester,
        controller: controller,
        newHeight: grownBy,
      );

      expect(controller.offset, hasScrolledUp ? positionBefore + grownBy : 0);
      await tester.pumpWidget(const SizedBox.shrink());
      controller.dispose();
    }
  });
}

const double _olderTextHeight = 3000;

Future<void> _pumpGrowingChat(
  WidgetTester tester, {
  required ScrollController controller,
  required double newHeight,
}) async {
  await tester.pumpWidget(
    wrapInApp(
      SingleChildScrollView(
        controller: controller,
        reverse: true,
        physics: const ReadingPositionPhysics(),
        child: SizedBox(height: _olderTextHeight + newHeight),
      ),
      platform: desktopPlatform,
    ),
  );
  await tester.pump();
}
