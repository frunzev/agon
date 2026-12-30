import 'dart:math';

import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/main_window/windows/native_windows.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/recording_native_windows.dart';

const int _largestOpeningCount = 8;

List<NativeWindowShape> _openRandomMainWindows(Random random) {
  final RecordingNativeWindows nativeWindows = RecordingNativeWindows();
  final AppWindowList windowList = AppWindowList(nativeWindows: nativeWindows);
  final int openingCount = 1 + random.nextInt(_largestOpeningCount);

  for (int i = 0; i < openingCount; i += 1) {
    if (random.nextBool()) {
      windowList.openStartingWindow();
    } else {
      windowList.openSectionWindow();
    }
  }

  final List<NativeWindowShape> shapes = <NativeWindowShape>[];
  for (final RecordingNativeWindow window in nativeWindows.opened) {
    shapes.add(window.shape);
  }
  return shapes;
}

void main() {
  test(
    'test_open_starting_window_property_never_narrower_than_wide_layout',
    () {
      final Random random = seededRandom(9101);

      for (int i = 0; i < propertyIterations; i += 1) {
        for (final NativeWindowShape shape in _openRandomMainWindows(random)) {
          final double smallestWidth = shape.smallestSize.width;

          expect(
            smallestWidth,
            greaterThanOrEqualTo(LayoutSize.mediumMinimumWidth),
          );
          expect(LayoutSize.forWidth(smallestWidth).isCompact, isFalse);
        }
      }
    },
  );

  test(
    'test_open_section_window_property_opens_no_smaller_than_its_minimum',
    () {
      final Random random = seededRandom(9102);

      for (int i = 0; i < propertyIterations; i += 1) {
        for (final NativeWindowShape shape in _openRandomMainWindows(random)) {
          expect(
            shape.size.width,
            greaterThanOrEqualTo(shape.smallestSize.width),
          );
          expect(
            shape.size.height,
            greaterThanOrEqualTo(shape.smallestSize.height),
          );
        }
      }
    },
  );

  test('test_open_run_window_property_keeps_its_own_compact_minimum', () {
    final Random random = seededRandom(9103);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RecordingNativeWindows nativeWindows = RecordingNativeWindows();
      final AppWindowList windowList = AppWindowList(
        nativeWindows: nativeWindows,
      );

      windowList.openRunWindow(
        runId: RunId('run-$i'),
        title: randomText(random),
      );

      final NativeWindowShape runShape = nativeWindows.opened.single.shape;
      expect(runShape.smallestSize, smallestRunWindowSize);
      expect(
        runShape.smallestSize.width,
        lessThan(mainWindowShape.smallestSize.width),
      );
    }
  });
}
