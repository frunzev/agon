import 'dart:math';

import 'package:agent_orchestration/shared/content/highlighted_spans.dart';
import 'package:agent_orchestration/shared/content/syntax_highlighting.dart';
import 'package:agent_orchestration/shared/content/syntax_languages.dart';
import 'package:agent_orchestration/shared/content/text_lines.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:flutter/painting.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../features/projects/browse_files/shown_code_lines.dart';
import '../../support/random_inputs.dart';

const List<String> _languageExtensions = <String>[
  'ts',
  'dart',
  'rs',
  'py',
  'rb',
  'sh',
  'json',
  'yaml',
  'swift',
];

SyntaxLanguage? _randomLanguage(Random random) {
  if (random.nextInt(4) == 0) {
    return null;
  }
  return findSyntaxLanguage(pickOne(random, _languageExtensions));
}

String _readPlainText(List<InlineSpan> spans) {
  return TextSpan(children: spans).toPlainText();
}

typedef _HighlightedCode = ({
  List<String> lines,
  List<List<InlineSpan>> spansByLine,
});

_HighlightedCode _highlightRandomCode(
  Random random, {
  required SyntaxLanguage? language,
}) {
  final List<String> lines = splitTextLines(randomCode(random));
  final List<List<InlineSpan>> spansByLine = highlightLineSpans(
    lines: lines,
    language: language,
    colors: lightAppColors,
  );
  return (lines: lines, spansByLine: spansByLine);
}

void main() {
  test('test_highlight_line_spans_property_each_line_reads_back_whole', () {
    final Random random = seededRandom(77001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _HighlightedCode code = _highlightRandomCode(
        random,
        language: _randomLanguage(random),
      );

      expect(code.spansByLine, hasLength(code.lines.length));
      for (int index = 0; index < code.lines.length; index += 1) {
        expect(_readPlainText(code.spansByLine[index]), code.lines[index]);
      }
    }
  });

  test('test_highlight_line_spans_property_plain_lines_stay_unstyled', () {
    final Random random = seededRandom(77002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _HighlightedCode code = _highlightRandomCode(
        random,
        language: null,
      );

      for (int index = 0; index < code.lines.length; index += 1) {
        final List<InlineSpan> spans = code.spansByLine[index];
        expect(spans, hasLength(1));
        expect(spans.single.style, isNull);
      }
    }
  });

  test('test_highlight_line_spans_property_spans_follow_the_tokens', () {
    final Random random = seededRandom(77003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> lines = splitTextLines(randomCode(random));
      final SyntaxLanguage language = findSyntaxLanguage(
        pickOne(random, _languageExtensions),
      )!;

      final List<List<InlineSpan>> spansByLine = highlightLineSpans(
        lines: lines,
        language: language,
        colors: lightAppColors,
      );

      final List<List<SyntaxToken>> tokensByLine = highlightLines(
        lines,
        language,
      );
      for (int index = 0; index < lines.length; index += 1) {
        final List<InlineSpan> spans = spansByLine[index];
        final List<SyntaxToken> tokens = tokensByLine[index];
        expect(spans, hasLength(tokens.length));
        for (int part = 0; part < tokens.length; part += 1) {
          final TextSpan span = spans[part] as TextSpan;
          expect(span.text, tokens[part].text);
          expect(span.style == null, tokens[part].kind == SyntaxKind.plain);
        }
      }
    }
  });
}
