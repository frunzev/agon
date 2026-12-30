import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/route_line.dart';
import 'package:agent_orchestration/features/devices/pair_device/route_line_painter.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:flutter/painting.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

void main() {
  testWidgets('test_route_line_property_renders_every_path_at_any_width', (
    WidgetTester tester,
  ) async {
    await expectRendersAtRandomWidths(
      tester,
      seed: 2201,
      buildChild: (Random random) => RouteLine(
        startName: randomText(random),
        endName: randomText(random),
        path: pickOne(random, RoutePath.values),
        badgeLabel: randomText(random),
        badgeIcon: pickOne(random, AppIconKind.values),
      ),
    );
  });

  test('test_route_path_property_only_broken_routes_are_red', () {
    for (final RoutePath path in RoutePath.values) {
      final Color lightColor = path.colorIn(lightAppColors);
      final Color darkColor = path.colorIn(darkAppColors);
      final RouteLinePainter painter = RouteLinePainter(
        path: path,
        color: lightColor,
      );
      final RouteLinePainter twin = RouteLinePainter(
        path: path,
        color: lightColor,
      );
      final RouteLinePainter darkPainter = RouteLinePainter(
        path: path,
        color: darkColor,
      );

      expect(lightColor == lightAppColors.danger, path == RoutePath.broken);
      expect(painter.shouldRepaint(twin), isFalse);
      expect(painter.shouldRepaint(darkPainter), isTrue);
    }
  });
}
