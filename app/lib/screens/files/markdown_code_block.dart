import 'package:flutter/widgets.dart';
import 'package:markdown/markdown.dart' as markdown;

import 'package:agent_orchestration/screens/files/file_kinds.dart';
import 'package:agent_orchestration/screens/files/highlighted_spans.dart';
import 'package:agent_orchestration/screens/files/syntax_languages.dart';
import 'package:agent_orchestration/screens/files/text_lines.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/code_block.dart';
import 'package:agent_orchestration/widgets/code_snippet.dart';

const String _classAttribute = 'class';
const String _languageClassPrefix = 'language-';
const String _unnamedCode = 'Code';

Widget buildMarkdownCodeBlock(BuildContext context, markdown.Element block) {
  final String code = block.textContent;
  final markdown.Node? content = block.children?.firstOrNull;
  final String languageClass = content is markdown.Element
      ? content.attributes[_classAttribute] ?? ''
      : '';
  final String name = languageClass.replaceFirst(_languageClassPrefix, '');
  final List<List<InlineSpan>> spansByLine = highlightLineSpans(
    lines: splitTextLines(code),
    language: findSyntaxLanguageFor(name) ?? findSyntaxLanguage(name),
    colors: context.colors,
  );
  return CodeSnippet(
    name: name.isEmpty ? _unnamedCode : name,
    copiedText: code,
    lines: <SnippetLine>[
      for (int index = 0; index < spansByLine.length; index += 1)
        SnippetLine(
          number: index + 1,
          change: LineChange.unchanged,
          spans: spansByLine[index],
        ),
    ],
  );
}
