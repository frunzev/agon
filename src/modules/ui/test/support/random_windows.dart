import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'app_harness.dart';
import 'random_inputs.dart';
import 'widget_harness.dart';

const double _lowestWindowHeight = 600;

typedef AppAtWidth = ({double width, AppNavigation navigation});

double randomWindowWidth(Random random) {
  return randomWidth(random, least: narrowestWidth, most: widestWidth);
}

Size randomPhoneOrDesktopWindowSize(Random random) {
  final double width = randomWindowWidth(random);
  return Size(width, pickOne(random, <double>[phoneHeight, desktopHeight]));
}

Size randomDesktopWindowSize(Random random) {
  final double width = randomWindowWidth(random);
  final double height = randomWidth(
    random,
    least: _lowestWindowHeight,
    most: desktopHeight,
  );
  return Size(width, height);
}

Future<AppAtWidth> pumpAppAtRandomWidth(
  WidgetTester tester, {
  required Random random,
  required AppRoute route,
  required AppDependencies dependencies,
}) async {
  final double width = randomWindowWidth(random);
  final AppNavigation navigation = await pumpApp(
    tester,
    size: Size(width, desktopHeight),
    route: route,
    dependencies: dependencies,
  );
  return (width: width, navigation: navigation);
}
