import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/shell/app_navigation.dart';

import 'run_page_header_pages.dart';

typedef OpenedRunPage = ({RunPageCase page, AppNavigation navigation});

Future<OpenedRunPage> openRandomRunPageInMainWindow(
  WidgetTester tester,
  Random random,
) async {
  final RunPageCase page = randomRunPageCase(random);
  final AppNavigation navigation = await openRunPageInMainWindow(
    tester,
    random: random,
    page: page,
    routesBelow: randomRoutesBelowRun(random),
    opener: null,
  );
  return (page: page, navigation: navigation);
}

Future<RunPageCase> openRandomRunPageInRunWindow(
  WidgetTester tester,
  Random random,
) async {
  final RunPageCase page = randomRunPageCase(random);
  await openRunPageInRunWindow(tester, page: page);
  return page;
}
