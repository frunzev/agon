import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/wrap_with_last_at_end.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _widestLine = 500;
const int _widestBox = 200;
const int _highestBox = 40;
const int _mostBoxes = 5;
const int _widestGap = 12;

List<Widget> _randomBoxes(Random random) {
  final int count = 1 + random.nextInt(_mostBoxes);
  return <Widget>[
    for (int index = 0; index < count; index += 1)
      SizedBox(
        key: ValueKey<int>(index),
        width: 1.0 + random.nextInt(_widestBox),
        height: 1.0 + random.nextInt(_highestBox),
      ),
  ];
}

Future<List<Rect>> _placeBoxes(
  WidgetTester tester, {
  required double lineWidth,
  required List<Widget> boxes,
  required Widget wrap,
}) async {
  await tester.pumpWidget(
    Directionality(
      textDirection: TextDirection.ltr,
      child: Align(
        alignment: Alignment.topLeft,
        child: SizedBox(width: lineWidth, child: wrap),
      ),
    ),
  );
  return <Rect>[
    for (final Widget box in boxes) tester.getRect(find.byWidget(box)),
  ];
}

void main() {
  testWidgets('test_wrap_with_last_at_end_property_only_the_last_of_several_'
      'boxes_moves', (WidgetTester tester) async {
    final Random random = seededRandom(270241);

    for (int i = 0; i < propertyIterations; i += 1) {
      final double lineWidth =
          (_widestBox + random.nextInt(_widestLine - _widestBox)).toDouble();
      final double gap = random.nextInt(_widestGap).toDouble();
      final List<Widget> boxes = _randomBoxes(random);
      final List<Rect> wrapped = await _placeBoxes(
        tester,
        lineWidth: lineWidth,
        boxes: boxes,
        wrap: Wrap(spacing: gap, runSpacing: gap, children: boxes),
      );

      final List<Rect> placed = await _placeBoxes(
        tester,
        lineWidth: lineWidth,
        boxes: boxes,
        wrap: WrapWithLastAtEnd(
          spacing: gap,
          runSpacing: gap,
          children: boxes,
        ),
      );

      final Rect lastWrapped = wrapped.last;
      final double movedBy = boxes.length > 1
          ? lineWidth - lastWrapped.right
          : 0;
      expect(placed, <Rect>[
        ...wrapped.take(boxes.length - 1),
        lastWrapped.translate(movedBy, 0),
      ]);
    }
  });
}
