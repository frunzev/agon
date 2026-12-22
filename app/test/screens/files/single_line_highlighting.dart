import 'package:agent_orchestration/screens/files/syntax_highlighting.dart';
import 'package:agent_orchestration/screens/files/syntax_languages.dart';

List<SyntaxToken> highlightLine(String line, SyntaxLanguage language) {
  final List<List<SyntaxToken>> highlightedLines = highlightLines(<String>[
    line,
  ], language);
  return highlightedLines.single;
}
