import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/screens/workflows.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../new_workflow_scene.dart';

typedef OpenedNewWorkflowScreen = ({
  AppNavigation navigation,
  List<AppRoute> routesBefore,
});

Future<void> pumpNewWorkflowScreenFor(
  WidgetTester tester,
  Random random,
  AppNavigation navigation,
) async {
  await pumpNewWorkflowScreen(
    tester,
    random,
    NewWorkflowScreen(navigation: navigation),
  );
}

Future<OpenedNewWorkflowScreen> openNewWorkflowScreen(
  WidgetTester tester,
  Random random,
) async {
  final AppNavigation navigation = buildNewWorkflowNavigation();
  final List<AppRoute> routesBefore = navigation.routes;
  await pumpNewWorkflowScreenFor(tester, random, navigation);
  return (navigation: navigation, routesBefore: routesBefore);
}
