import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/tool_text_block.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/log_block.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/chat/support/long_tool_texts.dart';
import '../../../support/random_inputs.dart';
import 'support/tool_view_scenes.dart';

void main() {
  testWidgets('test_tool_text_block_build_property_shows_the_whole_text', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(81001);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String text = randomTallText(random);

      final double width = await pumpAtRandomWidth(
        tester,
        random,
        ToolTextBlock(text: text, tone: pickOne(random, LineTone.values)),
      );

      expect(readShownText(tester), contains(text));
      expectNothingIsCutOff(tester);
      expectEveryTextInside(tester, width);
    }
  });

  testWidgets('test_tool_text_block_build_property_tall_text_scrolls', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(81002);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String text = randomTallText(random);

      await pumpAtRandomWidth(
        tester,
        random,
        ToolTextBlock(text: text, tone: LineTone.normal),
      );

      final Size blockSize = tester.getSize(find.byType(ToolTextBlock));
      expect(
        blockSize.height,
        lessThanOrEqualTo(AppSizes.logMaximumHeight + textTolerance),
      );
      expect(
        find.descendant(
          of: find.byType(ToolTextBlock),
          matching: find.byType(Scrollable),
        ),
        findsOneWidget,
      );
    }
  });

  testWidgets('test_tool_text_block_build_property_tone_colours_the_text', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(81003);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final LineTone tone = pickOne(random, LineTone.values);

      await pumpAtRandomWidth(
        tester,
        random,
        ToolTextBlock(text: randomLongToolText(random), tone: tone),
      );

      final Text shown = tester.widget<Text>(
        find.descendant(
          of: find.byType(ToolTextBlock),
          matching: find.byType(Text),
        ),
      );
      expect(shown.style?.color, tone.colorIn(lightAppColors));
    }
  });
}
