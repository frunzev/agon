import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'hovered_cursor.dart';

const String _noHint = '';

Finder findIconOnlyButtons() {
  return find.byElementPredicate(_isIconOnlyButton).hitTestable();
}

bool _isIconOnlyButton(Element element) {
  if (element.widget is! ButtonStyleButton) {
    return false;
  }

  final Finder button = find.byElementPredicate(
    (Element candidate) => identical(candidate, element),
  );
  final Finder words = find.descendant(
    of: button,
    matching: find.byType(RichText),
  );
  return words.evaluate().isEmpty;
}

Future<List<String>> readIconOnlyButtonHints(WidgetTester tester) async {
  final List<String> hints = <String>[];
  final int buttonCount = findIconOnlyButtons().evaluate().length;
  for (int index = 0; index < buttonCount; index += 1) {
    hints.add(await _readHint(tester, findIconOnlyButtons().at(index)));
  }
  return hints;
}

Future<String> _readHint(WidgetTester tester, Finder button) async {
  final TestGesture mouse = await hoverOver(tester, button);
  final Finder tooltip = find.ancestor(
    of: button,
    matching: find.byType(Tooltip),
  );
  String hint = _noHint;
  if (tooltip.evaluate().isNotEmpty) {
    hint = tester.widget<Tooltip>(tooltip.first).message ?? _noHint;
    expect(find.text(hint), findsOneWidget);
  }

  await leaveHover(tester, mouse);
  return hint;
}
