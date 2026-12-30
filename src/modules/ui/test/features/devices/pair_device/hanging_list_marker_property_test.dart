import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/numbered_list.dart';
import 'package:agent_orchestration/shared/content/markdown_view.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';

const double _textStart = 24;
const double _markerEnd = 20;
const double _tolerance = 0.5;
const int _mostEntries = 5;

Rect _readGlyphs(WidgetTester tester, String words) {
  final RenderParagraph paragraph = tester.renderObject<RenderParagraph>(
    find.descendant(of: find.text(words), matching: find.byType(RichText)),
  );
  final TextSelection everything = TextSelection(
    baseOffset: 0,
    extentOffset: words.length,
  );
  final Rect glyphs = paragraph.getBoxesForSelection(everything).last.toRect();
  return glyphs.shift(paragraph.localToGlobal(Offset.zero));
}

Future<int> _pumpMarkdownList(
  WidgetTester tester,
  Random random, {
  required String Function(int entry) writeMarker,
}) async {
  final int entryCount = 1 + random.nextInt(_mostEntries);
  await pumpAtRandomWidth(
    tester,
    random,
    child: MarkdownView(
      text: <String>[
        for (int entry = 1; entry <= entryCount; entry += 1)
          '${writeMarker(entry)} step $entry',
      ].join('\n'),
    ),
  );
  return entryCount;
}

void main() {
  testWidgets('test_numbered_list_property_numbers_hang_beside_the_text', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270261);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int entryCount = 1 + random.nextInt(_mostEntries);
      await pumpAtRandomWidth(
        tester,
        random,
        child: NumberedList(
          entries: <String>[
            for (int entry = 1; entry <= entryCount; entry += 1) 'step $entry',
          ],
        ),
      );

      for (int entry = 1; entry <= entryCount; entry += 1) {
        final RichText number = tester.widget(
          find.descendant(
            of: find.text('$entry.'),
            matching: find.byType(RichText),
          ),
        );
        expect(tester.getTopLeft(find.text('step $entry')).dx, _textStart);
        expect(
          _readGlyphs(tester, '$entry.').right,
          closeTo(_markerEnd, _tolerance),
        );
        expect(number.text.style?.fontWeight, isNot(AppFontWeights.bold));
      }
    }
  });

  testWidgets('test_markdown_view_property_markers_hang_beside_the_text', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270262);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int entryCount = await _pumpMarkdownList(
        tester,
        random,
        writeMarker: (int entry) => '$entry.',
      );

      for (int entry = 1; entry <= entryCount; entry += 1) {
        expect(
          _readGlyphs(tester, '$entry.').right,
          closeTo(_markerEnd, _tolerance),
        );
      }
    }
  });

  testWidgets('test_markdown_view_property_bullets_are_heavy_dots', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270263);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int entryCount = await _pumpMarkdownList(
        tester,
        random,
        writeMarker: (int _) => '-',
      );
      final Iterable<RichText> bullets = tester.widgetList<RichText>(
        find.descendant(of: find.text('•'), matching: find.byType(RichText)),
      );

      expect(bullets.length, entryCount);
      for (final RichText bullet in bullets) {
        expect(bullet.text.style?.fontWeight, FontWeight.w900);
      }
    }
  });
}
