import 'package:agent_orchestration/shared/content/code_view.dart';
import 'package:agent_orchestration/shared/content/markdown_code_block.dart';
import 'package:agent_orchestration/shared/content/markdown_spans.dart';
import 'package:agent_orchestration/shared/content/markdown_tables.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:agent_orchestration/shared/widgets/marked_line.dart';
import 'package:flutter/widgets.dart';
import 'package:markdown/markdown.dart' as markdown;

const String _bulletMarker = '•';
const TextStyle _bulletStyle = TextStyle(fontWeight: FontWeight.w900);
const String _uncheckedMarker = '☐';
const String _checkedMarker = '☑';
const String _space = ' ';
const String _listStartAttribute = 'start';
const String _checkedAttribute = 'checked';
const int _firstListNumber = 1;
const int _mostParserSteps = 10000000;
final RegExp _betweenWords = RegExp('[^-_.+A-Za-z0-9]+');
const int _topIndentDepth = 0;
const int _deepestIndentDepth = 6;
const String _titleTag = 'h1';
const Set<String> _subheadingTags = <String>{'h2', 'h3', 'h4', 'h5', 'h6'};
const String _paragraphTag = 'p';
const String _orderedListTag = 'ol';
const Set<String> _listTags = <String>{'ul', _orderedListTag};
const String _codeBlockTag = 'pre';
const String _quoteTag = 'blockquote';
const String _ruleTag = 'hr';
const String _tableTag = 'table';
const String _footnotesTag = 'section';
const String _checkboxTag = 'input';
const Set<String> _blockTags = <String>{
  _titleTag,
  ..._subheadingTags,
  _paragraphTag,
  ..._listTags,
  _codeBlockTag,
  _quoteTag,
  _ruleTag,
  _tableTag,
  _footnotesTag,
};

class MarkdownView extends StatelessWidget {
  const MarkdownView({
    required this.text,
    this.maximumWidth = AppSizes.measure,
    this.buildCodeBlock = buildCopyableCode,
    super.key,
  });

  final String text;
  final double maximumWidth;
  final CodeBlockBuilding buildCodeBlock;

  @override
  Widget build(BuildContext context) {
    if (_countParserSteps(text) > _mostParserSteps) {
      return CodeView(text: text, language: null);
    }

    final List<markdown.Node> nodes = markdown.Document(
      encodeHtml: false,
      extensionSet: gitHubMarkdownSyntax,
    ).parse(text);

    return Align(
      alignment: Alignment.topLeft,
      child: ConstrainedBox(
        constraints: BoxConstraints(maxWidth: maximumWidth),
        child: _buildFlow(context, nodes, _topIndentDepth),
      ),
    );
  }

  Widget _buildFlow(
    BuildContext context,
    List<markdown.Node> nodes,
    int indentDepth,
  ) {
    final List<Widget> blocks = <Widget>[];
    final List<markdown.Node> inlineRun = <markdown.Node>[];

    for (final markdown.Node node in nodes) {
      if (_isBlock(node)) {
        _addParagraph(context, inlineRun, blocks);
        blocks.add(
          _buildBlock(context, node as markdown.Element, indentDepth),
        );
      } else {
        inlineRun.add(node);
      }
    }
    _addParagraph(context, inlineRun, blocks);

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: spaceVertically(blocks, AppSpacing.space3),
    );
  }

  Widget _buildBlock(
    BuildContext context,
    markdown.Element element,
    int indentDepth,
  ) {
    final String tag = element.tag;
    final List<markdown.Node> children =
        element.children ?? const <markdown.Node>[];
    final bool canIndent = indentDepth < _deepestIndentDepth;

    if (tag == _titleTag) {
      return Semantics(
        header: true,
        child: buildMarkdownRichText(children, context.textStyles.heading),
      );
    }
    if (_subheadingTags.contains(tag)) {
      return Padding(
        padding: const EdgeInsets.only(top: AppSpacing.space3),
        child: Semantics(
          header: true,
          child: buildMarkdownRichText(children, context.textStyles.bodyBold),
        ),
      );
    }
    if (tag == _paragraphTag) {
      return buildMarkdownRichText(
        children,
        DefaultTextStyle.of(context).style,
      );
    }
    if (_listTags.contains(tag)) {
      return _buildList(context, element, indentDepth);
    }
    if (tag == _codeBlockTag) {
      return buildCodeBlock(context, element);
    }
    if (tag == _quoteTag && canIndent) {
      return Padding(
        padding: const EdgeInsets.only(left: AppSpacing.space5),
        child: _buildFlow(context, children, indentDepth + 1),
      );
    }
    if (tag == _quoteTag || tag == _footnotesTag) {
      return _buildFlow(context, children, indentDepth);
    }
    if (tag == _ruleTag) {
      return Container(height: AppBorders.thin, color: context.colors.line);
    }
    return buildMarkdownTable(context, element);
  }

  Widget _buildList(
    BuildContext context,
    markdown.Element list,
    int indentDepth,
  ) {
    final bool isOrdered = list.tag == _orderedListTag;
    final int firstNumber =
        int.tryParse(list.attributes[_listStartAttribute] ?? '') ??
        _firstListNumber;
    final List<markdown.Node> items = list.children ?? const <markdown.Node>[];
    final List<Widget> rows = <Widget>[];

    for (int index = 0; index < items.length; index += 1) {
      final markdown.Element listEntry = items[index] as markdown.Element;
      final List<markdown.Node> content =
          listEntry.children ?? const <markdown.Node>[];
      final String countedMarker = isOrdered
          ? '${firstNumber + index}.'
          : _bulletMarker;
      final String marker = _findTaskMarker(content) ?? countedMarker;
      rows.add(
        _buildListRow(
          context,
          marker: marker,
          content: content,
          indentDepth: indentDepth,
        ),
      );
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: spaceVertically(rows, AppSpacing.space1),
    );
  }

  Widget _buildListRow(
    BuildContext context, {
    required String marker,
    required List<markdown.Node> content,
    required int indentDepth,
  }) {
    if (indentDepth >= _deepestIndentDepth) {
      return _buildFlow(
        context,
        _placeMarkerInline(marker, content),
        indentDepth,
      );
    }

    return MarkedLine(
      marker: Text(
        marker,
        style: marker == _bulletMarker ? _bulletStyle : null,
      ),
      child: _buildFlow(context, content, indentDepth + 1),
    );
  }
}

int _countParserSteps(String text) {
  int steps = 0;
  for (final String word in text.split(_betweenWords)) {
    steps += word.length * word.length;
  }
  return steps;
}

bool _isBlock(markdown.Node node) {
  return node is markdown.Element && _blockTags.contains(node.tag);
}

void _addParagraph(
  BuildContext context,
  List<markdown.Node> inlineRun,
  List<Widget> blocks,
) {
  if (inlineRun.isEmpty) {
    return;
  }
  blocks.add(
    buildMarkdownRichText(inlineRun, DefaultTextStyle.of(context).style),
  );
  inlineRun.clear();
}

String? _findTaskMarker(List<markdown.Node> itemContent) {
  markdown.Node? first = itemContent.firstOrNull;
  if (first is markdown.Element && first.tag == _paragraphTag) {
    first = first.children?.firstOrNull;
  }
  if (first is! markdown.Element || first.tag != _checkboxTag) {
    return null;
  }
  if (first.attributes.containsKey(_checkedAttribute)) {
    return _checkedMarker;
  }
  return _uncheckedMarker;
}

List<markdown.Node> _placeMarkerInline(
  String marker,
  List<markdown.Node> content,
) {
  final markdown.Text markerText = markdown.Text('$marker$_space');
  final markdown.Node? first = content.firstOrNull;
  if (first is! markdown.Element || first.tag != _paragraphTag) {
    return <markdown.Node>[markerText, ...content];
  }

  final markdown.Element markedParagraph = markdown.Element(
    _paragraphTag,
    <markdown.Node>[markerText, ...?first.children],
  );
  return <markdown.Node>[markedParagraph, ...content.skip(1)];
}
