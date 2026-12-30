import 'package:agent_orchestration/shared/content/syntax_highlighting.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../shared/content/syntax_highlighting_inputs.dart';
import 'highlighted_random_lines.dart';

void expectEveryLineRejoined(HighlightedRandomLines highlightedLines) {
  final List<String> lines = highlightedLines.lines;
  final List<List<SyntaxToken>> highlighted = highlightedLines.highlighted;

  expect(highlighted, hasLength(lines.length));
  for (int index = 0; index < lines.length; index += 1) {
    expect(joinTokenTexts(highlighted[index]), lines[index]);
  }
}

void expectNoEmptyTokens(List<List<SyntaxToken>> highlighted) {
  for (final List<SyntaxToken> tokens in highlighted) {
    for (final SyntaxToken token in tokens) {
      expect(token.text, isNotEmpty);
    }
  }
}
