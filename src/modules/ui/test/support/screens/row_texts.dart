import 'package:agent_orchestration/shared/widgets/lists/stacked_list_row.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

const double _rowTopTolerance = 1;

bool _isRowBox(Widget widget) {
  return widget is StackedListRow || widget is TableRowInkWell;
}

Rect _findGlobalRect(Element element) {
  final RenderBox box = element.renderObject! as RenderBox;
  return box.localToGlobal(Offset.zero) & box.size;
}

List<String> readRowTextsAround(Finder shownName) {
  final Finder rowBox = find
      .ancestor(of: shownName, matching: find.byWidgetPredicate(_isRowBox))
      .first;
  final Rect band = _findGlobalRect(rowBox.evaluate().single);
  final List<String> texts = <String>[];
  for (final Element element in find.byType(RichText).evaluate()) {
    final double top = _findGlobalRect(element).top;
    final bool isInRow =
        top >= band.top - _rowTopTolerance && top < band.bottom;
    if (isInRow) {
      final RichText shown = element.widget as RichText;
      texts.add(shown.text.toPlainText());
    }
  }
  return texts;
}
