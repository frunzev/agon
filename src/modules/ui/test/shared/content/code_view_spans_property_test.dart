import 'dart:math';

import 'package:agent_orchestration/shared/content/syntax_highlighting.dart';
import 'package:agent_orchestration/shared/content/syntax_languages.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:flutter/painting.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../features/projects/browse_files/shown_code_lines.dart';
import '../../features/projects/browse_files/support/random_code_views.dart';
import '../../support/random_inputs.dart';

typedef _HighlightedPart = ({SyntaxToken token, TextSpan span});

final SyntaxLanguage _scriptLanguage = findSyntaxLanguage('ts')!;

Future<List<_HighlightedPart>> _pumpHighlightedParts(
  WidgetTester tester,
  Random random,
) async {
  final ShownRandomCode code = await pumpRandomCode(
    tester,
    random,
    language: _scriptLanguage,
  );
  final List<_HighlightedPart> parts = <_HighlightedPart>[];

  final List<List<SyntaxToken>> tokensByLine = highlightLines(
    code.lines,
    _scriptLanguage,
  );

  for (int index = 0; index < code.lines.length; index += 1) {
    final List<TextSpan> spans = readCodeSpans(code.shown[index]);
    final List<SyntaxToken> tokens = tokensByLine[index];
    expect(spans, hasLength(tokens.length));
    for (int part = 0; part < tokens.length; part += 1) {
      parts.add((token: tokens[part], span: spans[part]));
    }
  }
  return parts;
}

Future<void> _checkEveryHighlightedPart(
  WidgetTester tester, {
  required int seed,
  required void Function(_HighlightedPart part) check,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final List<_HighlightedPart> parts = await _pumpHighlightedParts(
      tester,
      random,
    );

    parts.forEach(check);
  }
}

void _expectSpanSpellsTheToken(_HighlightedPart part) {
  expect(part.span.text, part.token.text);
}

void _expectStyleMatchesTheDesignTokens(_HighlightedPart part) {
  final TextStyle? style = part.span.style;
  switch (part.token.kind) {
    case SyntaxKind.keyword:
      expect(style?.color, lightAppColors.codeKeyword);
    case SyntaxKind.string:
      expect(style?.color, lightAppColors.codeString);
    case SyntaxKind.function:
      expect(style?.color, lightAppColors.codeFunction);
    case SyntaxKind.number:
      expect(style?.color, lightAppColors.codeNumber);
    case SyntaxKind.plain:
      expect(style, isNull);
  }
}

void _expectSpanIsFlatText(_HighlightedPart part) {
  expect(part.span.text, isNotEmpty);
  expect(part.span.children, isNull);
}

void main() {
  testWidgets('test_build_spans_property_spans_match_the_highlighter', (
    WidgetTester tester,
  ) async {
    await _checkEveryHighlightedPart(
      tester,
      seed: 99808,
      check: _expectSpanSpellsTheToken,
    );
  });

  testWidgets('test_build_spans_property_plain_text_is_one_unstyled_span', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(99809);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownRandomCode code = await pumpRandomCode(
        tester,
        random,
        language: null,
      );

      for (int index = 0; index < code.lines.length; index += 1) {
        final List<TextSpan> spans = readCodeSpans(code.shown[index]);

        expect(spans, hasLength(1));
        expect(spans.single.text, code.lines[index]);
        expect(spans.single.style, isNull);
      }
    }
  });

  testWidgets('test_build_spans_property_spell_the_line_in_any_language', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(99810);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ShownRandomCode code = await pumpRandomCodeInRandomLanguage(
        tester,
        random,
      );

      for (int index = 0; index < code.lines.length; index += 1) {
        final StringBuffer spelled = StringBuffer();
        for (final TextSpan span in readCodeSpans(code.shown[index])) {
          spelled.write(span.text);
        }

        expect(spelled.toString(), code.lines[index]);
      }
    }
  });

  testWidgets('test_style_for_property_matches_the_design_tokens', (
    WidgetTester tester,
  ) async {
    await _checkEveryHighlightedPart(
      tester,
      seed: 99811,
      check: _expectStyleMatchesTheDesignTokens,
    );
  });

  testWidgets('test_style_for_property_one_kind_one_style', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(99812);
    final Map<SyntaxKind, Set<TextStyle?>> stylesByKind =
        <SyntaxKind, Set<TextStyle?>>{};

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<_HighlightedPart> parts = await _pumpHighlightedParts(
        tester,
        random,
      );
      for (final _HighlightedPart part in parts) {
        final Set<TextStyle?> styles = stylesByKind.putIfAbsent(
          part.token.kind,
          () => <TextStyle?>{},
        );
        styles.add(part.span.style);
      }
    }

    final Set<TextStyle?> distinctStyles = <TextStyle?>{};
    for (final Set<TextStyle?> styles in stylesByKind.values) {
      expect(styles, hasLength(1));
      distinctStyles.addAll(styles);
    }
    expect(distinctStyles, hasLength(stylesByKind.length));
  });

  testWidgets('test_style_for_property_highlighting_keeps_the_text', (
    WidgetTester tester,
  ) async {
    await _checkEveryHighlightedPart(
      tester,
      seed: 99813,
      check: _expectSpanIsFlatText,
    );
  });
}
