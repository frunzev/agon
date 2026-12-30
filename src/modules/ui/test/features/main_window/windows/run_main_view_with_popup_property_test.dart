import 'dart:math';

import 'package:agent_orchestration/features/main_window/menu/problem_messenger.dart';
import 'package:agent_orchestration/features/main_window/windows/app_windows_host.dart';
import 'package:agent_orchestration/features/main_window/windows/run_main_view_with_popup.dart';
import 'package:agent_orchestration/features/main_window/windows/window_channel.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/desktop/support/recording_desktop_surface.dart';
import '../../../support/random_inputs.dart';
import '../startup/support/pending_app_starts.dart';

const String _showMainWindowMethod = 'showMainWindow';
const int _mostRequests = 4;

void main() {
  testWidgets(
    'test_show_main_window_property_each_request_reaches_the_main_window',
    (WidgetTester tester) async {
      final Random random = seededRandom(270501);
      final List<String> methods = <String>[];
      tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        windowChannel,
        (MethodCall call) async {
          methods.add(call.method);
          return null;
        },
      );
      addTearDown(
        () => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
          windowChannel,
          null,
        ),
      );
      runMainViewWithPopup(
        startup: PendingAppStarts().buildStartup(),
        problemMessenger: ProblemMessenger(),
        desktopSurface: RecordingDesktopSurface(),
      );
      await tester.pump();
      final AppWindowsHost host = tester.widget(find.byType(AppWindowsHost));

      for (int i = 0; i < propertyIterations; i += 1) {
        final int requests = random.nextInt(_mostRequests);
        methods.clear();

        for (int request = 0; request < requests; request += 1) {
          host.onFullAppChosen();
        }

        expect(methods, List<String>.filled(requests, _showMainWindowMethod));
      }
    },
  );
}
