import 'dart:math';

import 'package:agent_orchestration/shared/presentation/host_text.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/random_repository_addresses.dart';
import '../../support/shown_text_lines.dart';
import '../../support/widget_harness.dart';

const String _letters = 'abcdefghijklmnopqrstuvwxyz';
const String _readOnlyHost = 'github.com';
const int _leastLabels = 2;
const int _labelCountSpan = 3;
const int _longestLabel = 9;
const int _mostHosts = 4;
const double _narrowestLine = 100;
const double _widestLine = 500;
final RegExp _wholeName = RegExp('[a-zA-Z.\u{200B}]+');
final RegExp _labelWithDot = RegExp(r'[a-zA-Z]+\.?');

String _randomHost(Random random) {
  final int labelCount = _leastLabels + random.nextInt(_labelCountSpan);
  final List<String> labels = <String>[
    for (int index = 0; index < labelCount; index += 1)
      randomCharacters(random, _letters, 1 + random.nextInt(_longestLabel)),
  ];
  return labels.join('.');
}

List<String> _randomHosts(Random random) {
  final int count = 1 + random.nextInt(_mostHosts);
  return <String>[
    _readOnlyHost,
    for (int index = 0; index < count; index += 1) _randomHost(random),
  ];
}

double _measureWidth(RenderParagraph paragraph, TextSelection selection) {
  double width = 0;
  for (final TextBox box in paragraph.getBoxesForSelection(selection)) {
    width += box.right - box.left;
  }
  return width;
}

void _expectWholeWhereItFits(RenderParagraph paragraph, RegExp part) {
  final double lineWidth = paragraph.constraints.maxWidth;
  final String shownText = paragraph.text.toPlainText();

  for (final RegExpMatch match in part.allMatches(shownText)) {
    final TextSelection selection = TextSelection(
      baseOffset: match.start,
      extentOffset: match.end,
    );
    if (_measureWidth(paragraph, selection) <= lineWidth) {
      final String reason = '${match.group(0)} on $lineWidth';
      expect(countLinesOf(paragraph, selection), 1, reason: reason);
    }
  }
}

void main() {
  testWidgets('test_describe_container_network_property_names_stay_whole', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(930108);

    for (int i = 0; i < propertyIterations; i += 1) {
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: _narrowestLine, most: _widestLine),
        child: MixedText(describeContainerNetwork(_randomHosts(random))),
      );

      final RenderParagraph paragraph = tester.renderObject(
        find.descendant(
          of: find.byType(MixedText),
          matching: find.byType(RichText),
        ),
      );
      _expectWholeWhereItFits(paragraph, _wholeName);
      _expectWholeWhereItFits(paragraph, _labelWithDot);
    }
  });
}
