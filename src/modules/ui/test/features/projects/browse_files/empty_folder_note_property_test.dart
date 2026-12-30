import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/empty_folder_note.dart';
import 'package:agent_orchestration/features/projects/browse_files/tree_indent.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const int _deepestDepth = 12;

Future<double> _pumpNote(
  WidgetTester tester, {
  required double width,
  required int depth,
  required String message,
}) async {
  await pumpScrollableAtWidth(
    tester,
    width: width,
    child: EmptyFolderNote(depth: depth, message: message),
  );
  return width;
}

void main() {
  testWidgets('test_build_property_shows_exactly_its_message', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100811);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String message = randomWordPhrase(random);
      await _pumpNote(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        depth: random.nextInt(_deepestDepth),
        message: message,
      );

      expect(find.text(message), findsOneWidget);
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_build_property_text_starts_past_the_tree_indent', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100812);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int depth = random.nextInt(_deepestDepth);
      final String message = randomWordPhrase(random);
      final double width = await _pumpNote(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        depth: depth,
        message: message,
      );

      final double textLeft = tester.getTopLeft(find.text(message)).dx;
      expect(
        textLeft,
        greaterThan(describeTreeIndent(depth: depth, rowWidth: width)),
      );
    }
  });

  testWidgets('test_build_property_long_messages_wrap_inside_the_row', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(100813);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String message = List<String>.generate(
        1 + random.nextInt(30),
        (int _) => randomWordPhrase(random),
      ).join(' ');
      final double width = await _pumpNote(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        depth: random.nextInt(_deepestDepth),
        message: message,
      );

      final Rect textRect = tester.getRect(find.text(message));
      expect(tester.takeException(), isNull);
      expect(textRect.right, lessThanOrEqualTo(width));
    }
  });
}
