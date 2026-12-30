import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_theme.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/lists/item_action.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'hovered_cursor.dart';
import 'random_inputs.dart';
import 'widget_harness.dart';

const int _mostRows = 5;
const int _mostActionsPerRow = 4;
const double _firstWideWidth = LayoutSize.mediumMinimumWidth;
const double _lastCompactWidth = LayoutSize.mediumMinimumWidth - 1;

typedef RowEvents = List<String>;

final class RandomMenuRow {
  const RandomMenuRow({
    required this.index,
    required this.data,
    required this.opens,
  });

  final int index;
  final ListRowData data;
  final bool opens;

  String get title => 'Row $index';

  List<String> get cellTexts {
    return <String>[title, '$title first', '$title second', '$title end'];
  }
}

ItemAction _buildRecordingAction(
  int rowIndex,
  int actionIndex,
  RowEvents log,
) {
  final String label = 'Row $rowIndex action $actionIndex';
  return ItemAction(label: label, onSelected: () => log.add(label));
}

RandomMenuRow buildRandomMenuRow(
  Random random,
  int index,
  RowEvents log, {
  required int leastActionCount,
}) {
  final int actionCount =
      leastActionCount +
      random.nextInt(_mostActionsPerRow - leastActionCount + 1);
  final bool opens = random.nextBool();
  final String title = 'Row $index';
  final ListRowData data = ListRowData(
    key: ValueKey<int>(index),
    main: ListRowMain(title: title),
    meta: <Widget>[Text('$title first'), Text('$title second')],
    end: Text('$title end'),
    onTap: opens ? () => log.add('$title tap') : null,
    menuActions: <ItemAction>[
      for (int action = 0; action < actionCount; action += 1)
        _buildRecordingAction(index, action, log),
    ],
  );
  return RandomMenuRow(index: index, data: data, opens: opens);
}

List<RandomMenuRow> buildRandomMenuRows(
  Random random,
  RowEvents log, {
  required int leastActionCount,
}) {
  final int count = 1 + random.nextInt(_mostRows);
  return <RandomMenuRow>[
    for (int index = 0; index < count; index += 1)
      buildRandomMenuRow(
        random,
        index,
        log,
        leastActionCount: leastActionCount,
      ),
  ];
}

Future<void> pumpMenuRows(
  WidgetTester tester, {
  required List<RandomMenuRow> rows,
  required double width,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableAtWidth(
    tester,
    width: width,
    child: Theme(
      data: buildLightAppTheme().copyWith(
        platform: platformMeantByWidth(width),
        hoverColor: hoverProbeColor,
      ),
      child: ResponsiveList(
        columns: buildStandardColumns(const <String>['A', 'B', 'C', 'D']),
        rows: <ListRowData>[for (final RandomMenuRow row in rows) row.data],
      ),
    ),
  );
}

double randomWideListWidth(Random random) {
  return randomWidth(random, least: _firstWideWidth, most: widestWidth);
}

double randomCompactListWidth(Random random) {
  return randomWidth(random, least: narrowestWidth, most: _lastCompactWidth);
}

double randomAnyListWidth(Random random) {
  return randomWidth(random, least: narrowestWidth, most: widestWidth);
}
