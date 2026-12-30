import 'package:agent_orchestration/shared/content/file_kinds.dart';
import 'package:agent_orchestration/shared/content/highlighted_spans.dart';
import 'package:agent_orchestration/shared/content/syntax_languages.dart';
import 'package:agent_orchestration/shared/content/text_lines.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:agent_orchestration/shared/widgets/code_snippet.dart';
import 'package:flutter/widgets.dart';
import 'package:markdown/markdown.dart' as markdown;

const String _classAttribute = 'class';
const String _languageClassPrefix = 'language-';
const String _wordsBehindLanguageAttribute = 'data-metadata';
const String _unnamedCode = 'Code';
final RegExp _lastLineBreak = RegExp(r'\n$');

typedef CodeBlockBuilding = Widget Function(
  BuildContext context,
  markdown.Element block,
);

String _readLanguageName(markdown.Element block) {
  final markdown.Node? content = block.children?.firstOrNull;
  final String languageClass = content is markdown.Element
      ? content.attributes[_classAttribute] ?? ''
      : '';
  return languageClass.replaceFirst(_languageClassPrefix, '');
}

String _nameCode(markdown.Element block) {
  final String? fileName = block.attributes[_wordsBehindLanguageAttribute];
  if (fileName != null) {
    return fileName;
  }
  final String languageName = _readLanguageName(block);
  return languageName.isEmpty ? _unnamedCode : languageName;
}

List<List<InlineSpan>> _highlightCode(
  BuildContext context,
  markdown.Element block,
) {
  final String name = _readLanguageName(block);
  return highlightLineSpans(
    lines: splitTextLines(block.textContent),
    language: findSyntaxLanguageFor(name) ?? findSyntaxLanguage(name),
    colors: context.colors,
  );
}

Widget buildCopyableCode(BuildContext context, markdown.Element block) {
  final List<List<InlineSpan>> spansByLine = _highlightCode(context, block);

  return CodeSnippet(
    name: _nameCode(block),
    copiedText: block.textContent.replaceFirst(_lastLineBreak, ''),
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

Widget buildPlainCode(BuildContext context, markdown.Element block) {
  return CodePanel(
    lines: <Widget>[
      for (final List<InlineSpan> spans in _highlightCode(context, block))
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: AppSpacing.space4),
          child: Text.rich(TextSpan(children: spans)),
        ),
    ],
  );
}
