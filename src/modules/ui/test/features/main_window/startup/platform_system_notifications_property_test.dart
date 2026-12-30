import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/platform_system_notifications.dart';
import 'package:agent_orchestration/shared/background/system_notifications.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  test('test_find_platform_system_notifications_property_only_macos', () {
    final Random random = seededRandom(88311);
    final SystemNotifications? onMacOS = findPlatformSystemNotifications(
      TargetPlatform.macOS,
    );
    expect(onMacOS, isNotNull);

    for (int i = 0; i < propertyIterations; i += 1) {
      final TargetPlatform platform = pickOne(random, TargetPlatform.values);

      final SystemNotifications? found = findPlatformSystemNotifications(
        platform,
      );

      expect(found, platform == TargetPlatform.macOS ? same(onMacOS) : isNull);
    }
  });
}
