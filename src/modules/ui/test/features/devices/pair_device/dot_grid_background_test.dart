import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/dot_grid_background.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_theme.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const double _largestSide = 3000;

void main() {
  testWidgets('test_dot_grid_background_property_shows_the_latest_child', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7602);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String label = 'child $i ${randomText(random)}';

      await tester.pumpWidget(
        MaterialApp(
          theme: buildLightAppTheme(),
          home: DotGridBackground(child: Text(label)),
        ),
      );

      expect(find.text(label), findsOneWidget);
      expect(find.byType(Text), findsOneWidget);
    }
  });

  test('test_list_dot_grid_centers_property_tiles_cover_the_area', () {
    final Random random = seededRandom(7601);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Size area = Size(
        random.nextDouble() * _largestSide,
        random.nextDouble() * _largestSide,
      );
      final List<Offset> centers = listDotGridCenters(area);

      final int columns = (area.width / AppSpacing.space5).ceil();
      final int rows = (area.height / AppSpacing.space5).ceil();
      expect(centers.length, columns * rows, reason: '$area');

      for (final Offset center in centers) {
        final double column =
            (center.dx - AppSpacing.space5 / 2) / AppSpacing.space5;
        final double row =
            (center.dy - AppSpacing.space5 / 2) / AppSpacing.space5;
        expect(column, column.roundToDouble(), reason: '$center');
        expect(row, row.roundToDouble(), reason: '$center');
        expect(column, inInclusiveRange(0, columns - 1));
        expect(row, inInclusiveRange(0, rows - 1));
      }
    }
  });
}
