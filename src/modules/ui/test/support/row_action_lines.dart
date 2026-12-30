import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

const double _sameLineTolerance = 1;

bool _isRowAction(Widget widget) {
  return widget is AppButton || widget is AppIconButton;
}

List<double> _readCentres(WidgetTester tester, Finder parts) {
  final int partCount = parts.evaluate().length;
  return <double>[
    for (int i = 0; i < partCount; i += 1) tester.getCenter(parts.at(i)).dy,
  ];
}

void expectActionsOnTheLineOfTheirRow(WidgetTester tester, Finder list) {
  final List<double> rowCentres = _readCentres(
    tester,
    find.descendant(of: list, matching: find.byType(ListRowMain)),
  );
  final List<double> actionCentres = _readCentres(
    tester,
    find.descendant(of: list, matching: find.byWidgetPredicate(_isRowAction)),
  );

  for (final double actionCentre in actionCentres) {
    expect(
      rowCentres,
      contains(closeTo(actionCentre, _sameLineTolerance)),
      reason: 'action at $actionCentre',
    );
  }
}
