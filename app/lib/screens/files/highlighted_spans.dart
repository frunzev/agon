import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/screens/files/syntax_highlighting.dart';
import 'package:agent_orchestration/screens/files/syntax_languages.dart';
import 'package:agent_orchestration/theme/app_colors.dart';

const TextStyle _keywordStyle = TextStyle(color: AppColors.action);
const TextStyle _stringStyle = TextStyle(color: AppColors.attention);
const TextStyle _functionStyle = TextStyle(fontWeight: FontWeight.w700);

TextStyle? _styleSyntaxKind(SyntaxKind kind) {
  return switch (kind) {
    SyntaxKind.keyword => _keywordStyle,
    SyntaxKind.string => _stringStyle,
    SyntaxKind.function => _functionStyle,
    SyntaxKind.plain => null,
  };
}

List<List<InlineSpan>> highlightLineSpans({
  required List<String> lines,
  required SyntaxLanguage? language,
}) {
  if (language == null) {
    return <List<InlineSpan>>[
      for (final String line in lines) <InlineSpan>[TextSpan(text: line)],
    ];
  }

  return <List<InlineSpan>>[
    for (final List<SyntaxToken> tokens in highlightLines(lines, language))
      <InlineSpan>[
        for (final SyntaxToken token in tokens)
          TextSpan(text: token.text, style: _styleSyntaxKind(token.kind)),
      ],
  ];
}
