import 'dart:math';

import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_page.dart';
import 'package:agent_orchestration/features/main_window/windows/open_app_window.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/recording_native_windows.dart';

const int _largestWindowCount = 6;

int _countFrontRequests(RecordingNativeWindows nativeWindows) {
  int frontRequestCount = 0;
  for (final RecordingNativeWindow window in nativeWindows.opened) {
    frontRequestCount += window.frontRequests;
  }
  return frontRequestCount;
}

void _openRandomWindows(AppWindowList windowList, Random random) {
  final int windowCount = random.nextInt(_largestWindowCount);
  for (int opened = 0; opened < windowCount; opened += 1) {
    if (random.nextBool()) {
      windowList.openStartingWindow();
    } else {
      windowList.openSectionWindow();
    }
  }
}

void main() {
  test('test_show_starting_window_property_opens_one_only_when_missing', () {
    final Random random = seededRandom(4111);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RecordingNativeWindows nativeWindows = RecordingNativeWindows();
      final AppWindowList windowList = AppWindowList(
        nativeWindows: nativeWindows,
      );
      _openRandomWindows(windowList, random);
      final List<OpenAppWindow> before = windowList.windows;
      final List<OpenAppWindow> startingWindows = <OpenAppWindow>[
        for (final OpenAppWindow window in before)
          if (window.page is StartingWindowPage) window,
      ];

      windowList.showStartingWindow();

      if (startingWindows.isEmpty) {
        expect(windowList.windows, hasLength(before.length + 1));
        expect(windowList.windows.last.page, isA<StartingWindowPage>());
        expect(_countFrontRequests(nativeWindows), 0);
        continue;
      }
      final RecordingNativeWindow front =
          startingWindows.first.nativeWindow as RecordingNativeWindow;
      expect(windowList.windows, before);
      expect(front.frontRequests, 1);
      expect(_countFrontRequests(nativeWindows), 1);
    }
  });
}
