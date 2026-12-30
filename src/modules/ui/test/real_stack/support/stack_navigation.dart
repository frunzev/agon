import 'package:agent_orchestration/features/main_window/menu/side_rail.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'stack_waiting.dart';

final RegExp _shownPairingCode = RegExp(r'^[0-9A-Z]{5}-[0-9A-Z]{5}$');

Finder findRailLink(String label) {
  return find.descendant(
    of: find.byType(SideRail),
    matching: find.text(label),
  );
}

bool _isPageHeaderTitled(Widget widget, String title) {
  return widget is PageHeader && widget.title == title;
}

Finder findPageTitle(String title) {
  return find.byWidgetPredicate(
    (Widget widget) => _isPageHeaderTitled(widget, title),
  );
}

Finder findShownPairingCode() {
  return find.byWidgetPredicate((Widget widget) {
    if (widget is! Text) {
      return false;
    }
    final String? shownText = widget.data;
    return shownText != null && _shownPairingCode.hasMatch(shownText);
  });
}

String readShownPairingCode(WidgetTester tester) {
  final Text code = tester.widget<Text>(findShownPairingCode());
  return code.data!;
}

Future<void> openRailSection(
  WidgetTester tester, {
  required String label,
  required String pageTitle,
}) async {
  await tapAndWait(
    tester,
    findRailLink(label),
    expected: findPageTitle(pageTitle),
  );
}

Future<void> openSectionItem(
  WidgetTester tester, {
  required String sectionTitle,
  required String itemTitle,
  required String pageTitle,
}) async {
  await openRailSection(tester, label: sectionTitle, pageTitle: sectionTitle);
  await tapAndWait(
    tester,
    find.text(itemTitle),
    expected: findPageTitle(pageTitle),
  );
  await waitUntilGone(tester, findPageTitle(sectionTitle));
}

Future<void> openDevices(WidgetTester tester) async {
  await openRailSection(tester, label: 'Devices', pageTitle: 'Devices');
}
