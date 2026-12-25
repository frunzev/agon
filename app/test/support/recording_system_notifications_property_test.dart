import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'random_inputs.dart';
import 'recording_system_notifications.dart';

const int _mostNotifications = 10;

void main() {
  test('test_show_property_every_kept_notification_stays_shown', () async {
    final Random random = seededRandom(310071);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RecordingSystemNotifications notifications =
          RecordingSystemNotifications();
      final int count = random.nextInt(_mostNotifications);
      final List<String> keptTexts = <String>[];

      for (int number = 0; number < count; number += 1) {
        final String identifier = 'cause $number';
        final String text = '$number ${randomText(random)}';
        await notifications.show(identifier: identifier, text: text);
        if (random.nextBool()) {
          await notifications.withdraw(identifier);
        } else {
          keptTexts.add(text);
        }
      }

      expect(notifications.shownTexts, keptTexts);
      expect(notifications.permissionRequestCount, count);
      await notifications.close();
    }
  });

  test('test_refusePermission_property_nothing_shows_afterwards', () async {
    final Random random = seededRandom(310072);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RecordingSystemNotifications notifications =
          RecordingSystemNotifications()..refusePermission();
      await notifications.show(
        identifier: randomText(random),
        text: randomText(random),
      );

      expect(notifications.shownTexts, isEmpty);
      expect(notifications.permissionRequestCount, 1);
      await notifications.close();
    }
  });

  test('test_openNotification_property_tells_which_one_was_opened', () async {
    final Random random = seededRandom(310073);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RecordingSystemNotifications notifications =
          RecordingSystemNotifications()..leaveApp();
      final List<String> openedIdentifiers = <String>[];
      notifications.openedIdentifiers.listen(openedIdentifiers.add);
      final int count = 1 + random.nextInt(_mostNotifications);
      for (int number = 0; number < count; number += 1) {
        await notifications.show(
          identifier: 'cause $number',
          text: 'text $number',
        );
      }
      final int opened = random.nextInt(count);

      notifications.openNotification('text $opened');

      expect(openedIdentifiers, <String>['cause $opened']);
      expect(notifications.isAppInForeground.value, isTrue);
      expect(notifications.shownTexts, isNot(contains('text $opened')));
      await notifications.close();
    }
  });
}
