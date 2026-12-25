import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

final RegExp _unbreakableWord = RegExp(r'[^\s-]+');

int _countLinesOf(RenderParagraph paragraph, TextSelection selection) {
  final Set<int> lineTops = <int>{
    for (final TextBox box in paragraph.getBoxesForSelection(selection))
      box.top.round(),
  };
  return lineTops.length;
}

int countShownLines(WidgetTester tester, Finder shownText) {
  final RenderParagraph paragraph = tester.renderObject(
    find.descendant(
      of: shownText,
      matching: find.byType(RichText),
      matchRoot: true,
    ),
  );
  final int length = paragraph.text.toPlainText().length;
  return _countLinesOf(
    paragraph,
    TextSelection(baseOffset: 0, extentOffset: length),
  );
}

List<String> listCutWords(WidgetTester tester, Finder shownArea) {
  final List<String> cutWords = <String>[];
  final Iterable<RenderParagraph> paragraphs = tester
      .renderObjectList<RenderParagraph>(
        find.descendant(of: shownArea, matching: find.byType(RichText)),
      );

  for (final RenderParagraph paragraph in paragraphs) {
    final String shownText = paragraph.text.toPlainText();
    for (final Match word in _unbreakableWord.allMatches(shownText)) {
      final TextSelection selection = TextSelection(
        baseOffset: word.start,
        extentOffset: word.end,
      );
      if (_countLinesOf(paragraph, selection) > 1) {
        cutWords.add(word.group(0)!);
      }
    }
  }
  return cutWords;
}
