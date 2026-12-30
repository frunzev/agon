import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../app_harness.dart';
import '../random_windows.dart';

Future<AppNavigation> openRouteAtRandomWidth(
  WidgetTester tester, {
  required Random random,
  required AppRoute sectionRoute,
  required AppRoute openedRoute,
  required AppDependencies dependencies,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  final AppAtWidth app = await pumpAppAtRandomWidth(
    tester,
    random: random,
    route: sectionRoute,
    dependencies: dependencies,
  );

  app.navigation.openRoute(openedRoute);
  await pumpFrames(tester);
  return app.navigation;
}
