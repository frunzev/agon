import 'dart:math';

import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_page.dart';
import 'package:agent_orchestration/features/main_window/windows/open_app_window.dart';
import 'package:agent_orchestration/features/main_window/windows/several_windows_support.dart';
import 'package:agent_orchestration/features/main_window/windows/window_channel.dart';
import 'package:agent_orchestration/features/main_window/windows/window_menu.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/recording_native_windows.dart';

AppWindowList _pressMenuItem(String method, {required int presses}) {
  final AppWindowList windowList = AppWindowList(
    nativeWindows: RecordingNativeWindows(),
  );
  for (int press = 0; press < presses; press += 1) {
    answerWindowMenu(MethodCall(method), windowList: windowList);
  }
  return windowList;
}

void main() {
  test('test_supports_several_windows_property_only_computers_with_api', () {
    for (final TargetPlatform platform in TargetPlatform.values) {
      expect(
        supportsSeveralWindows(platform),
        platform == TargetPlatform.macOS,
        reason: platform.name,
      );
    }
  });

  test('test_answer_window_menu_property_new_window_opens_main_window', () {
    final Random random = seededRandom(8201);
    for (int i = 0; i < propertyIterations; i += 1) {
      final int presses = 1 + random.nextInt(4);
      final AppWindowList windowList = _pressMenuItem(
        openNewWindowMethod,
        presses: presses,
      );

      expect(windowList.windows, hasLength(presses));
      for (final AppWindowPage page in <AppWindowPage>[
        for (final OpenAppWindow window in windowList.windows) window.page,
      ]) {
        expect(page, isA<SectionWindowPage>());
      }
    }
  });

  test(
    'test_listen_to_window_menu_property_native_presses_open_windows',
    () async {
      final TestWidgetsFlutterBinding binding =
          TestWidgetsFlutterBinding.ensureInitialized();
      final Random random = seededRandom(8203);
      for (int i = 0; i < propertyIterations; i += 1) {
        final AppWindowList windowList = AppWindowList(
          nativeWindows: RecordingNativeWindows(),
        );
        final int presses = random.nextInt(4);

        listenToWindowMenu(windowList);
        for (int press = 0; press < presses; press += 1) {
          await binding.defaultBinaryMessenger.handlePlatformMessage(
            windowChannel.name,
            windowChannel.codec.encodeMethodCall(
              const MethodCall(openNewWindowMethod),
            ),
            null,
          );
        }

        expect(windowList.windows, hasLength(presses));
      }
      windowChannel.setMethodCallHandler(null);
    },
  );

  test('test_answer_window_menu_property_reopen_brings_a_window_back', () {
    final AppWindowList windowList = AppWindowList(
      nativeWindows: RecordingNativeWindows(),
    );

    answerWindowMenu(const MethodCall(reopenMethod), windowList: windowList);
    answerWindowMenu(const MethodCall(reopenMethod), windowList: windowList);

    expect(windowList.windows.single.page, isA<StartingWindowPage>());
  });

  test('test_answer_window_menu_property_keeps_one_starting_window', () {
    final Random random = seededRandom(8204);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int presses = 1 + random.nextInt(4);
      final AppWindowList windowList = _pressMenuItem(
        showStartingWindowMethod,
        presses: presses,
      );

      expect(windowList.windows.single.page, isA<StartingWindowPage>());
    }
  });

  test('test_answer_window_menu_property_unknown_calls_are_refused', () {
    final Random random = seededRandom(8202);
    final AppWindowList windowList = AppWindowList(
      nativeWindows: RecordingNativeWindows(),
    );
    for (int i = 0; i < propertyIterations; i += 1) {
      final String method = 'unknown-${randomText(random)}';
      expect(
        () => answerWindowMenu(MethodCall(method), windowList: windowList),
        throwsA(isA<MissingPluginException>()),
      );
    }
    expect(windowList.windows, isEmpty);
  });
}
