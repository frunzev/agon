import 'package:agent_orchestration/features/main_window/startup/node_startup_gate.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/main_window/windows/window_channel.dart';
import 'package:agent_orchestration/main.dart' as app;
import 'package:flutter/foundation.dart';
import 'package:flutter/src/foundation/_features.dart';
import 'package:flutter/src/widgets/_window.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'recording_windowing_owner.dart';

void main() {
  testWidgets('test_main_property_only_mac_starts_in_a_window_of_its_own', (
    WidgetTester tester,
  ) async {
    isWindowingEnabled = true;
    final WidgetsBinding binding = tester.binding;
    final WindowingOwner earlierOwner = binding.windowingOwner;

    for (final TargetPlatform platform in TargetPlatform.values) {
      final RecordingWindowingOwner owner = RecordingWindowingOwner(
        tester.view,
      );
      binding.windowingOwner = owner;
      debugDefaultTargetPlatformOverride = platform;

      app.main();
      await tester.pump();
      await tester.pump();

      final bool isMac = platform == TargetPlatform.macOS;
      expect(owner.opened, hasLength(isMac ? 1 : 0), reason: platform.name);
      for (final RecordingWindowController window in owner.opened) {
        expect(window.shape.title, mainWindowShape.title);
        expect(window.shape.size, mainWindowShape.size);
      }
      expect(find.byType(NodeStartupGate), findsOneWidget);
    }

    debugDefaultTargetPlatformOverride = null;
    binding.windowingOwner = earlierOwner;
    isWindowingEnabled = false;
    windowChannel.setMethodCallHandler(null);
  });
}
