import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

Future<void> expectAppRoutesRenderAtRandomWidths(
  WidgetTester tester, {
  required int seed,
  required List<AppRoute> routes,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final double width = randomWidth(
      random,
      least: narrowestWidth,
      most: widestWidth,
    );
    final AppRoute route = pickOne(random, routes);
    await pumpApp(
      tester,
      size: Size(width, desktopHeight),
      route: route,
      dependencies: buildGalleryDependencies(),
    );

    expect(tester.takeException(), isNull, reason: '$route at $width');
  }
}
