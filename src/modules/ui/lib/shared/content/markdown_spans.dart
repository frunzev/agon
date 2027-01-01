import 'package:agent_orchestration/shared/content/inline_code.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:flutter/widgets.dart';
import 'package:markdown/markdown.dart' as markdown;

const String _softLineBreak = '\n';
const String _space = ' ';
const int _firstHalfCharacter = 0xD800;
const int _lastHalfCharacter = 0xDFFF;
const int _unknownCharacter = 0xFFFD;
const String _inlineCodeTag = 'code';
const String _emphasisTag = 'em';
const String _strongTag = 'strong';
const String _strikethroughTag = 'del';
const String _linkTag = 'a';
const String _lineBreakTag = 'br';
const String _imageTag = 'img';
const String _imageAltAttribute = 'alt';
const TextStyle _inlineCodeScale = TextStyle(fontSize: AppFontSizes.small);
const TextStyle _emphasisStyle = TextStyle(fontStyle: FontStyle.italic);
const TextStyle _strongStyle = TextStyle(fontWeight: AppFontWeights.bold);
const TextStyle _strikethroughStyle = TextStyle(
  decoration: TextDecoration.lineThrough,
);
const TextStyle _linkStyle = TextStyle(decoration: TextDecoration.underline);

String mendHalfCharacters(String text) {
  return String.fromCharCodes(
    text.runes.map(
      (int rune) => rune >= _firstHalfCharacter && rune <= _lastHalfCharacter
          ? _unknownCharacter
          : rune,
    ),
  );
}

Text buildMarkdownRichText(List<markdown.Node> nodes, TextStyle style) {
  return Text.rich(
    TextSpan(
      children: <InlineSpan>[
        for (final markdown.Node node in nodes) _buildSpan(node),
      ],
    ),
    style: style,
  );
}

InlineSpan _buildSpan(markdown.Node node) {
  if (node is! markdown.Element) {
    final String text = node.textContent.replaceAll(_softLineBreak, _space);
    return TextSpan(text: mendHalfCharacters(text));
  }

  final List<InlineSpan> children = <InlineSpan>[
    for (final markdown.Node child in node.children ?? const <markdown.Node>[])
      _buildSpan(child),
  ];
  switch (node.tag) {
    case _inlineCodeTag:
      return WidgetSpan(
        alignment: PlaceholderAlignment.baseline,
        baseline: TextBaseline.alphabetic,
        style: _inlineCodeScale,
        child: InlineCode(mendHalfCharacters(node.textContent)),
      );
    case _emphasisTag:
      return TextSpan(children: children, style: _emphasisStyle);
    case _strongTag:
      return TextSpan(children: children, style: _strongStyle);
    case _strikethroughTag:
      return TextSpan(children: children, style: _strikethroughStyle);
    case _linkTag:
      return TextSpan(children: children, style: _linkStyle);
    case _lineBreakTag:
      return const TextSpan(text: _softLineBreak);
    case _imageTag:
      final String description = node.attributes[_imageAltAttribute] ?? '';
      return TextSpan(text: mendHalfCharacters(description));
    default:
      return TextSpan(children: children);
  }
}
