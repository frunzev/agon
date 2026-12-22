import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../../../support/app_harness.dart';
import '../../support/random_page_windows.dart';
import '../new_item_harness.dart';

Future<AppNavigation> openNewItemInRandomWindow(
  WidgetTester tester, {
  required Random random,
  required DraftKind kind,
  required AppDependencies dependencies,
}) async {
  final DraftableFormRoute formRoute = newItemRoutes[kind]!;
  await tester.pumpWidget(const SizedBox.shrink());
  final AppNavigation navigation = await pumpApp(
    tester,
    size: randomPageWindowSize(random),
    route: SectionRoute(formRoute.section),
    dependencies: dependencies,
  );
  navigation.openRoute(formRoute);
  navigation.openRoute(ItemDraftingRoute(formRoute));
  await pumpFrames(tester);
  return navigation;
}
