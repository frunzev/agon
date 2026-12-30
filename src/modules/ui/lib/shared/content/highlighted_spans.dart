import 'package:agent_orchestration/shared/content/syntax_highlighting.dart';
import 'package:agent_orchestration/shared/content/syntax_languages.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:flutter/widgets.dart';

TextStyle? _styleSyntaxKind(SyntaxKind kind, AppColors colors) {
  return switch (kind) {
    SyntaxKind.keyword => TextStyle(color: colors.codeKeyword),
    SyntaxKind.string => TextStyle(color: colors.codeString),
    SyntaxKind.function => TextStyle(color: colors.codeFunction),
    SyntaxKind.number => TextStyle(color: colors.codeNumber),
    SyntaxKind.plain => null,
  };
}

List<List<InlineSpan>> highlightLineSpans({
  required List<String> lines,
  required SyntaxLanguage? language,
  required AppColors colors,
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
          TextSpan(
            text: token.text,
            style: _styleSyntaxKind(token.kind, colors),
          ),
      ],
  ];
}
