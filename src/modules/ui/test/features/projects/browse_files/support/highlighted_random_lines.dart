import 'dart:math';

import 'package:agent_orchestration/shared/content/syntax_highlighting.dart';
import 'package:agent_orchestration/shared/content/syntax_languages.dart';

import '../../../../shared/content/syntax_highlighting_inputs.dart';

const int _lineCountBound = 8;

typedef RandomLineMaker = String Function(Random random);

typedef HighlightedRandomLines = ({
  SyntaxLanguage language,
  List<String> lines,
  List<List<SyntaxToken>> highlighted,
});

HighlightedRandomLines highlightRandomLines(
  Random random,
  RandomLineMaker makeLine,
) {
  final SyntaxLanguage language = randomSyntaxLanguage(random);
  final List<String> lines = <String>[
    for (int line = 0; line < random.nextInt(_lineCountBound); line += 1)
      makeLine(random),
  ];
  final List<List<SyntaxToken>> highlighted = highlightLines(lines, language);
  return (language: language, lines: lines, highlighted: highlighted);
}

List<SyntaxKind> listTokenKinds(List<SyntaxToken> tokens) {
  return <SyntaxKind>[for (final SyntaxToken token in tokens) token.kind];
}
