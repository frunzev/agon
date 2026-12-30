import 'dart:math';

import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_page.dart';
import 'package:agent_orchestration/features/main_window/windows/open_app_window.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/recording_native_windows.dart';

const int _stepsPerSequence = 12;

List<OpenAppWindow> _listPopups(AppWindowList windowList) {
  return <OpenAppWindow>[
    for (final OpenAppWindow window in windowList.windows)
      if (window.page is AgonPopupPage) window,
  ];
}

TextEditingController _readPopupMessage(AppWindowList windowList) {
  final AppWindowPage page = _listPopups(windowList).single.page;
  return (page as AgonPopupPage).navigation.agonMessage;
}

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  test('test_agon_popup_property_never_more_than_one', () {
    final Random random = seededRandom(6401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppWindowList windowList = AppWindowList(
        nativeWindows: RecordingNativeWindows(),
      );
      final List<VoidCallback> changes = <VoidCallback>[
        windowList.openAgonPopup,
        windowList.closeAgonPopup,
        windowList.toggleAgonPopup,
        windowList.openSectionWindow,
        windowList.showStartingWindow,
        windowList.reopen,
      ];

      for (int step = 0; step < _stepsPerSequence; step += 1) {
        final bool wasOpen = _listPopups(windowList).isNotEmpty;
        final VoidCallback change = pickOne(random, changes);
        change();

        final List<OpenAppWindow> popups = _listPopups(windowList);
        final bool isOpen = popups.isNotEmpty;
        expect(popups.length, lessThanOrEqualTo(1));
        if (change == windowList.toggleAgonPopup) {
          expect(isOpen, !wasOpen);
        } else if (change == windowList.openAgonPopup) {
          expect(isOpen, isTrue);
        } else if (change == windowList.closeAgonPopup) {
          expect(isOpen, isFalse);
        } else {
          expect(isOpen, wasOpen);
        }
      }
    }
  });

  test(
    'test_open_agon_popup_property_only_the_popup_lies_over_other_apps',
    () {
      final Random random = seededRandom(6402);

      for (int i = 0; i < propertyIterations; i += 1) {
        final RecordingNativeWindows nativeWindows = RecordingNativeWindows();
        final AppWindowList windowList = AppWindowList(
          nativeWindows: nativeWindows,
        );
        for (int window = 0; window < random.nextInt(3); window += 1) {
          windowList.openSectionWindow();
        }
        windowList.openAgonPopup();

        expect(
          nativeWindows.opened
              .where((RecordingNativeWindow window) => window.isPopup)
              .length,
          1,
        );
        expect(nativeWindows.opened.last.isPopup, isTrue);
      }
    },
  );

  test('test_open_agon_popup_property_a_started_message_is_kept', () {
    final Random random = seededRandom(6404);
    final AppWindowList windowList = AppWindowList(
      nativeWindows: RecordingNativeWindows(),
    );

    for (int i = 0; i < propertyIterations; i += 1) {
      final String startedMessage = randomText(random);
      windowList.openAgonPopup();
      _readPopupMessage(windowList).text = startedMessage;
      windowList
        ..closeAgonPopup()
        ..openAgonPopup();

      expect(_readPopupMessage(windowList).text, startedMessage);
    }
  });

  test('test_reopen_property_the_popup_never_stands_in_for_the_app', () {
    final Random random = seededRandom(6403);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppWindowList windowList = AppWindowList(
        nativeWindows: RecordingNativeWindows(),
      )..openAgonPopup();
      final int openCount = random.nextInt(3);
      for (int window = 0; window < openCount; window += 1) {
        windowList.openSectionWindow();
      }

      windowList.reopen();

      expect(windowList.windows.length, 1 + max(1, openCount));
    }
  });
}
