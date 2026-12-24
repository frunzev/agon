import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

typedef ShownText = ({String words, Color color, Color background});

List<ShownText> readShownTexts() {
  final List<ShownText> shownTexts = <ShownText>[];
  for (final Element element in find.byType(RichText).evaluate()) {
    final Color background = _findBackground(element);
    final RichText shown = element.widget as RichText;
    _collectSpan(shown.text, const TextStyle(), background, shownTexts);
  }
  return shownTexts;
}

void _collectSpan(
  InlineSpan span,
  TextStyle inheritedStyle,
  Color background,
  List<ShownText> shownTexts,
) {
  if (span is! TextSpan) {
    return;
  }

  final TextStyle style = inheritedStyle.merge(span.style);
  final String words = span.text ?? '';
  final Color? color = style.color;
  if (words.trim().isNotEmpty && color != null) {
    shownTexts.add((
      words: words,
      color: color,
      background: style.backgroundColor ?? background,
    ));
  }

  for (final InlineSpan child in span.children ?? const <InlineSpan>[]) {
    _collectSpan(child, style, background, shownTexts);
  }
}

Color _findBackground(Element shownText) {
  final List<Color> layers = <Color>[];
  Widget below = shownText.widget;
  shownText.visitAncestorElements((Element ancestor) {
    final Color? layer = _readFill(ancestor.widget, below);
    below = ancestor.widget;
    if (layer != null) {
      layers.add(layer);
    }
    return layer == null || layer.a < 1;
  });

  Color background = layers.last;
  for (final Color layer in layers.reversed.skip(1)) {
    background = Color.alphaBlend(layer, background);
  }
  return background;
}

Color? _readFill(Widget widget, Widget below) {
  return switch (widget) {
    ColoredBox(:final Color color) => color,
    Material(:final Color? color) => color,
    DecoratedBox(:final Decoration decoration) => _readDecoration(decoration),
    Table(:final List<TableRow> children) => _readRowFill(children, below),
    _ => null,
  };
}

Color? _readRowFill(List<TableRow> rows, Widget cell) {
  for (final TableRow row in rows) {
    if (row.children.contains(cell)) {
      return _readDecoration(row.decoration);
    }
  }
  return null;
}

Color? _readDecoration(Decoration? decoration) {
  return switch (decoration) {
    BoxDecoration(:final Color? color) => color,
    ShapeDecoration(:final Color? color) => color,
    _ => null,
  };
}
