import 'dart:math';

import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_table.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const List<String> _longCellTexts = <String>[
  'Commands and pushes',
  'Everywhere except experiments',
  'Yesterday 18:20',
  'office-server',
];
const double _narrowestTable = 520;
const int _fewestNameParts = 3;
const int _extraPartChoices = 3;
const List<String> _nameParts = <String>[
  'conference',
  'warehouse',
  'basement',
  'reception',
];

String _randomLongName(Random random) {
  final int partCount = _fewestNameParts + random.nextInt(_extraPartChoices);
  final String joiner = pickOne(random, const <String>['-', '']);
  return <String>[
    for (int i = 0; i < partCount; i += 1) pickOne(random, _nameParts),
  ].join(joiner);
}

void main() {
  testWidgets('test_list_table_property_cells_never_break_a_word', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(8301);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomWidth(
        random,
        least: LayoutSize.mediumMinimumWidth,
        most: widestWidth,
      );
      final String longText = pickOne(random, _longCellTexts);
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: ResponsiveList(
          columns: buildColumnsWithAction(const <String>[
            'Repo',
            'Branch',
            'Last task',
            'Agents can',
            '',
          ]),
          rows: <ListRowData>[
            ListRowData(
              main: const ListRowMain(title: 'demo-app'),
              meta: <Widget>[
                const Text('main'),
                const Text('None yet'),
                Text(longText),
              ],
              end: const SizedBox(width: 92, height: 40),
            ),
          ],
        ),
      );

      final double tableRight = tester.getRect(find.byType(Table)).right;
      expect(
        tableRight,
        lessThanOrEqualTo(width + 0.5),
        reason: 'width $width',
      );

      final RenderParagraph paragraph = tester.renderObject(
        find.text(longText),
      );
      final double longestWord = paragraph.getMinIntrinsicWidth(
        double.infinity,
      );
      expect(
        paragraph.size.width,
        greaterThanOrEqualTo(longestWord - 0.5),
        reason: 'width $width, "$longText"',
      );
    }
  });

  testWidgets('test_list_table_property_a_long_name_stays_in_its_column', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270297);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomWidth(
        random,
        least: _narrowestTable,
        most: LayoutSize.mediumMinimumWidth,
      );
      final String name = _randomLongName(random);
      final bool isNameFirst = random.nextBool();
      final String nextText = isNameFirst ? 'Runner' : '2';
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: ListTable(
          heading: ListHeading.shown,
          columns: buildStandardColumns(const <String>[
            'Name',
            'Role',
            'Free slots',
            'Status',
          ]),
          rows: <ListRowData>[
            ListRowData(
              main: ListRowMain.monospace(
                title: isNameFirst ? name : 'laptop',
              ),
              meta: <Widget>[
                Text(isNameFirst ? nextText : name),
                const Text('2'),
              ],
              end: const SizedBox(width: 148, height: 40),
            ),
          ],
        ),
      );

      final Rect shownName = tester.getRect(find.text(name));
      final Rect nextCell = tester.getRect(find.text(nextText));
      expect(
        shownName.right,
        lessThan(nextCell.left),
        reason: 'width $width, "$name" first: $isNameFirst',
      );
    }
  });
}
