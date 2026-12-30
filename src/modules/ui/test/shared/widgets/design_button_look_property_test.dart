import 'dart:math';

import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:agent_orchestration/shared/widgets/code_snippet.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/random_width_pages.dart';
import '../../support/widget_harness.dart';

const double _touchIconButtonWidth = 54;
const double _denseIconButtonWidth = 42;
const String _buttonWords = 'Approve';

double? _readFontSize(WidgetTester tester, String words) {
  final RichText shown = tester.widget<RichText>(
    find.descendant(of: find.text(words), matching: find.byType(RichText)),
  );
  return shown.text.style?.fontSize;
}

void main() {
  testWidgets(
    'test_app_icon_button_property_a_filled_one_has_the_space_of_a_button',
    (WidgetTester tester) async {
      final Random random = seededRandom(270201);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final double width = await pumpAtRandomWidth(
          tester,
          random,
          child: Center(
            child: AppIconButton.secondary(
              label: _buttonWords,
              icon: pickOne(random, AppIconKind.values),
              onPressed: () {},
            ),
          ),
        );

        final double expectedWidth = densityMeantByWidth(width).isTouch
            ? _touchIconButtonWidth
            : _denseIconButtonWidth;
        final Size size = tester.getSize(find.byType(AppIconButton));
        expect(size.width, expectedWidth, reason: 'width $width');
      }
    },
  );

  testWidgets(
    'test_app_button_property_words_are_as_large_as_the_text_around_them',
    (WidgetTester tester) async {
      final Random random = seededRandom(270202);
      const List<double> fontSizes = <double>[
        AppFontSizes.small,
        AppFontSizes.body,
        AppFontSizes.heading,
      ];

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final double fontSize = fontSizes[i % fontSizes.length];
        await pumpAtRandomWidth(
          tester,
          random,
          child: DefaultTextStyle.merge(
            style: TextStyle(fontSize: fontSize),
            child: AppButton.secondary(label: _buttonWords, onPressed: () {}),
          ),
        );

        expect(_readFontSize(tester, _buttonWords), fontSize);
      }
    },
  );

  testWidgets('test_code_snippet_property_copy_is_as_small_as_the_name', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270203);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpAtRandomWidth(
        tester,
        random,
        child: CodeSnippet(
          name: 'lib/main.dart',
          lines: const <SnippetLine>[],
          copiedText: randomText(random),
        ),
      );

      expect(_readFontSize(tester, copyCodeLabel), AppFontSizes.small);
    }
  });
}
