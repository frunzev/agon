import 'package:agent_orchestration/shared/widgets/fact_list.dart';
import 'package:agent_orchestration/shared/widgets/label_chip.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_panel.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

typedef FactPlace = ({String term, Rect name, Rect value});

Finder _findInFacts(Finder wanted) {
  return find.descendant(of: find.byType(FactList), matching: wanted);
}

Finder _findFactValue(Fact fact) {
  final Widget? content = fact.content;
  if (content != null) {
    return _findInFacts(find.byWidget(content));
  }
  return _findInFacts(
    find.byWidgetPredicate(
      (Widget widget) => switch (widget) {
        ChipList(:final List<String> labels) => identical(labels, fact.chips),
        MixedText(:final List<TextSegment> segments) => identical(
          segments,
          fact.description,
        ),
        _ => false,
      },
    ),
  );
}

List<FactPlace> readFactPlaces(WidgetTester tester) {
  final FactList list = tester.widget(find.byType(FactList));
  return <FactPlace>[
    for (final Fact fact in list.facts)
      (
        term: fact.term,
        name: tester.getRect(_findInFacts(find.text(fact.term))),
        value: tester.getRect(_findFactValue(fact)),
      ),
  ];
}

void expectFactsInOnePanel(WidgetTester tester) {
  final Rect panel = tester.getRect(_findInFacts(find.byType(ListPanel)));
  final List<FactPlace> places = readFactPlaces(tester);

  expect(places.length, greaterThan(1));
  for (final FactPlace place in places) {
    final Rect row = place.name.expandToInclude(place.value);
    expect(panel.expandToInclude(row), panel, reason: place.term);
  }
}
