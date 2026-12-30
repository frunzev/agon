import 'dart:math';

import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'app_harness.dart';
import 'fakes/gallery_dependencies.dart';
import 'random_inputs.dart';
import 'widget_harness.dart';

Future<double> pumpAtRandomWidth(
  WidgetTester tester,
  Random random, {
  required Widget child,
  double least = narrowestWidth,
  double most = widestWidth,
}) async {
  final double width = randomWidth(random, least: least, most: most);
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableAtWidth(tester, width: width, child: child);
  return width;
}

Future<double> pumpPageAtRandomWidth(
  WidgetTester tester,
  Random random, {
  required AppRoute route,
  double least = narrowestWidth,
  double most = widestWidth,
}) async {
  final double width = randomWidth(random, least: least, most: most);
  await pumpApp(
    tester,
    size: Size(width, desktopHeight),
    route: route,
    dependencies: buildGalleryDependencies(),
  );
  return width;
}
