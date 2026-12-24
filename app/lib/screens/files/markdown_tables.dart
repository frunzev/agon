import 'package:flutter/widgets.dart';
import 'package:markdown/markdown.dart' as markdown;

import 'package:agent_orchestration/screens/files/markdown_spans.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';

const String _headerCellTag = 'th';
const EdgeInsets _tableCellPadding = EdgeInsets.symmetric(
  horizontal: AppSpacing.space2,
  vertical: AppSpacing.space1,
);

final markdown.ExtensionSet gitHubMarkdownSyntax = markdown.ExtensionSet(
  <markdown.BlockSyntax>[
    for (final markdown.BlockSyntax syntax
        in markdown.ExtensionSet.gitHubFlavored.blockSyntaxes)
      if (syntax is markdown.TableSyntax)
        const ParagraphFallbackTableSyntax()
      else
        syntax,
  ],
  markdown.ExtensionSet.gitHubFlavored.inlineSyntaxes,
);

Widget buildMarkdownTable(BuildContext context, markdown.Element table) {
  final List<TableRow> rows = <TableRow>[
    for (final markdown.Node section in table.children!)
      for (final markdown.Node row in (section as markdown.Element).children!)
        TableRow(
          children: <Widget>[
            for (final markdown.Node cell
                in (row as markdown.Element).children!)
              _buildTableCell(context, cell as markdown.Element),
          ],
        ),
  ];

  return Table(
    border: TableBorder.all(color: context.colors.line),
    children: rows,
  );
}

Widget _buildTableCell(BuildContext context, markdown.Element cell) {
  final TextStyle style = cell.tag == _headerCellTag
      ? context.textStyles.bodyBold
      : context.textStyles.body;

  return Padding(
    padding: _tableCellPadding,
    child: buildMarkdownRichText(
      context,
      cell.children ?? const <markdown.Node>[],
      style,
    ),
  );
}

final class ParagraphFallbackTableSyntax extends markdown.TableSyntax {
  const ParagraphFallbackTableSyntax();

  @override
  markdown.Node? parse(markdown.BlockParser parser) {
    final markdown.Node? table = super.parse(parser);
    if (table != null) {
      return table;
    }
    return const markdown.ParagraphSyntax().parse(parser);
  }
}
