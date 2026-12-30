import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/tree_indent.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const int _deepestDepth = 40;
const double _largestIndentShare = 0.4;

int _randomDepth(Random random) => random.nextInt(_deepestDepth);

double _randomRowWidth(Random random) {
  return randomWidth(random, least: narrowestWidth, most: widestWidth);
}

void main() {
  test('test_describe_tree_indent_property_never_passes_its_share_of_row', () {
    final Random random = seededRandom(100801);

    for (int i = 0; i < propertyIterations; i += 1) {
      final double rowWidth = _randomRowWidth(random);

      final double indent = describeTreeIndent(
        depth: _randomDepth(random),
        rowWidth: rowWidth,
      );

      expect(indent, lessThanOrEqualTo(rowWidth * _largestIndentShare));
      expect(indent, greaterThan(0));
    }
  });

  test('test_describe_tree_indent_property_deeper_never_indents_less', () {
    final Random random = seededRandom(100802);

    for (int i = 0; i < propertyIterations; i += 1) {
      final double rowWidth = _randomRowWidth(random);
      final int depth = _randomDepth(random);

      final double shallowIndent = describeTreeIndent(
        depth: depth,
        rowWidth: rowWidth,
      );
      final double deeperIndent = describeTreeIndent(
        depth: depth + 1,
        rowWidth: rowWidth,
      );

      expect(deeperIndent, greaterThanOrEqualTo(shallowIndent));
    }
  });

  test('test_describe_tree_indent_property_wide_rows_step_one_per_depth', () {
    final Random random = seededRandom(100803);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int depth = _randomDepth(random);
      final double wideEnough =
          (AppSpacing.space2 + (depth + 1) * AppSpacing.space5) /
          _largestIndentShare;

      final double indent = describeTreeIndent(
        depth: depth,
        rowWidth: wideEnough,
      );
      final double deeperIndent = describeTreeIndent(
        depth: depth + 1,
        rowWidth: wideEnough,
      );

      expect(indent, AppSpacing.space2 + depth * AppSpacing.space5);
      expect(deeperIndent - indent, AppSpacing.space5);
    }
  });
}
