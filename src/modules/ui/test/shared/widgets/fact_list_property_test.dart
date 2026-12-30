import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/fact_list.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_divider.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const int _largestFactCount = 6;
const double _panelEdges = 8;
const double _pixelTolerance = 0.01;

double _measureColumns(int count) {
  final double gaps = (count - 1) * AppSpacing.space3;
  return count * AppSizes.factColumnMinimumWidth + gaps;
}

Fact _randomFact(Random random, int index) {
  final String term = 'Term $index';
  final String text = 'Fact $index';
  if (random.nextBool()) {
    return Fact.content(term: term, content: Text(text));
  }
  return Fact(term: term, description: <TextSegment>[TextSegment(text)]);
}

List<Fact> _buildFacts(Random random, {required int count}) {
  return <Fact>[
    for (int index = 0; index < count; index += 1) _randomFact(random, index),
  ];
}

List<Fact> _randomFacts(Random random) {
  return _buildFacts(random, count: 1 + random.nextInt(_largestFactCount));
}

void main() {
  test('test_count_fact_columns_property_fills_the_width_without_squeeze', () {
    final Random random = seededRandom(88391);

    for (int i = 0; i < propertyIterations; i += 1) {
      final double width = randomWidth(random, least: 0, most: widestWidth);
      final int factCount = 1 + random.nextInt(_largestFactCount);

      final int columns = countFactColumns(width: width, factCount: factCount);

      expect(columns, inInclusiveRange(1, factCount));
      if (columns > 1) {
        expect(_measureColumns(columns), lessThanOrEqualTo(width));
      }
      if (columns < factCount) {
        expect(_measureColumns(columns + 1), greaterThan(width));
      }
    }
  });

  testWidgets('test_fact_list_property_sets_facts_beside_terms_with_room', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88392);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final bool hasRoom = random.nextBool();
      final double width = hasRoom
          ? randomWidth(
              random,
              least: AppSizes.sideBySideFactMinimumWidth + _panelEdges,
              most: widestWidth,
            )
          : randomWidth(
              random,
              least: narrowestWidth,
              most: AppSizes.sideBySideFactMinimumWidth - _pixelTolerance,
            );
      final List<Fact> facts = _randomFacts(random);
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: FactList(facts: facts),
      );

      for (int index = 0; index < facts.length; index += 1) {
        final Rect term = tester.getRect(find.text('Term $index'));
        final Rect fact = tester.getRect(find.text('Fact $index'));
        if (hasRoom) {
          expect(fact.left, greaterThan(term.right));
        } else {
          expect(fact.left, term.left);
          expect(fact.top, greaterThanOrEqualTo(term.bottom));
        }
      }
    }
  });

  testWidgets('test_fact_list_property_dividers_stand_only_between_facts', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88394);

    for (int count = 0; count <= _largestFactCount; count += 1) {
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: FactList(facts: _buildFacts(random, count: count)),
      );

      expect(find.textContaining('Term'), findsNWidgets(count));
      expect(find.byType(RowDivider), findsNWidgets(max(0, count - 1)));
    }
  });

  testWidgets('test_fact_row_property_puts_facts_in_equal_columns', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88393);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final double width = randomWidth(
        random,
        least: narrowestWidth,
        most: widestWidth,
      );
      final List<Fact> facts = _randomFacts(random);
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: FactRow(facts: facts),
      );

      final Set<double> columnStarts = <double>{};
      for (int index = 0; index < facts.length; index += 1) {
        final Offset term = tester.getTopLeft(find.text('Term $index'));
        final Offset fact = tester.getTopLeft(find.text('Fact $index'));
        expect(fact.dx, term.dx);
        expect(fact.dy, greaterThan(term.dy));
        columnStarts.add(term.dx.roundToDouble());
      }
      expect(
        columnStarts,
        hasLength(countFactColumns(width: width, factCount: facts.length)),
      );
    }
  });
}
