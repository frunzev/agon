import 'dart:math';

import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';

const List<String> _labels = <String>['Name', 'First', 'Second', 'State'];
const double _endWidth = 160;
const double _columnGap = 16;
const double _rowStart = 19;
const double _rowEnd = 17;
const double _flexibleShares = 4;
const double _firstShare = 2;
const double _tolerance = 1;

void main() {
  testWidgets('test_build_standard_columns_property_stand_as_on_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270221);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await pumpAtRandomWidth(
        tester,
        random,
        least: LayoutSize.mediumMinimumWidth,
        child: ResponsiveList(
          columns: buildStandardColumns(_labels),
          rows: const <ListRowData>[
            ListRowData(
              main: ListRowMain(title: 'app'),
              meta: <Widget>[Text('a'), Text('b')],
              end: Text('on'),
            ),
          ],
        ),
      );

      final double shared =
          width - _rowStart - _rowEnd - 3 * _columnGap - _endWidth;
      final double share = shared / _flexibleShares;
      final double firstLeft = _rowStart + _firstShare * share + _columnGap;
      final double secondLeft = firstLeft + share + _columnGap;
      expect(
        tester.getTopLeft(find.text('a')).dx,
        closeTo(firstLeft, _tolerance),
        reason: 'width $width',
      );
      expect(
        tester.getTopLeft(find.text('b')).dx,
        closeTo(secondLeft, _tolerance),
        reason: 'width $width',
      );
    }
  });
}
