import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../../shared/content/markdown_view_inputs.dart';
import '../markdown_github_inputs.dart';

const int mostMarkdownTableColumns = 8;

TableCells randomMarkdownTableCells(Random random) {
  return randomTableCells(
    random,
    1 + random.nextInt(mostMarkdownTableColumns),
  );
}

Future<TableCells> pumpRandomMarkdownTable(
  WidgetTester tester,
  Random random,
) async {
  final TableCells cells = randomMarkdownTableCells(random);

  await pumpMarkdown(tester, random, renderMarkdownTable(cells));
  return cells;
}
