import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/gallery/gallery_workspaces.dart';
import '../../support/random_device_records.dart';
import '../../support/random_inputs.dart';
import '../bridge/support/random_moments.dart';

const int _secondsInFiveDays = 5 * Duration.secondsPerDay;
const int _countdownMicrosecondSpan = 20 * Duration.microsecondsPerMinute;
final RegExp _countdownPattern = RegExp(r'^Expires in (\d+):(\d\d)$');

Duration _randomSpanUpToFiveDays(Random random) {
  return Duration(
    seconds: random.nextInt(_secondsInFiveDays),
    microseconds: random.nextInt(Duration.microsecondsPerSecond),
  );
}

Duration _randomAge(Random random) {
  return _randomSpanUpToFiveDays(random) - const Duration(minutes: 1);
}

Duration _ageNearOneMinute(Random random) {
  const int spread = 2 * Duration.microsecondsPerSecond;
  final int microseconds =
      Duration.microsecondsPerMinute - spread ~/ 2 + random.nextInt(spread);
  return Duration(microseconds: microseconds);
}

int? _shownCountdownSeconds(String text) {
  final RegExpMatch? match = _countdownPattern.firstMatch(text);
  if (match == null) {
    return null;
  }
  final int minutes = int.parse(match.group(1)!);
  final int seconds = int.parse(match.group(2)!);
  return minutes * Duration.secondsPerMinute + seconds;
}

typedef _DeviceSeenFrom = ({Device device, DeviceId thisDeviceId});

_DeviceSeenFrom _randomDeviceSeenFrom(Random random) {
  final Device device = randomDeviceRecord(random, approvedBy: null);
  final DeviceId thisDeviceId = random.nextBool()
      ? device.id
      : const DeviceId('elsewhere');
  return (device: device, thisDeviceId: thisDeviceId);
}

AppServerStatus _loseServerOn(DeviceId deviceId) {
  return AppServerStatus(
    address: galleryAppServerStatus.address,
    state: AppServerState.unreachable,
    lastConnectedAt: galleryAppServerStatus.lastConnectedAt,
    retryInterval: galleryAppServerStatus.retryInterval,
    deviceId: deviceId,
  );
}

void main() {
  test('test_describe_last_seen_property_never_empty_never_just_now', () {
    final Random random = seededRandom(97261);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DateTime now = randomPreciseMoment(random);
      final DateTime lastSeen = now.subtract(_randomAge(random));

      final String text = describeLastSeen(lastSeen, now);

      expect(text.trim(), isNotEmpty);
      expect(text, isNot('Just now'));
      expect(describeLastSeen(lastSeen, now), text);
    }
  });

  test('test_describe_last_seen_property_now_ends_at_exactly_a_minute', () {
    final Random random = seededRandom(97262);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DateTime now = randomPreciseMoment(random);
      final Duration age = _ageNearOneMinute(random);

      final String text = describeLastSeen(now.subtract(age), now);

      final bool isPresent = age < const Duration(minutes: 1);
      expect(text, isPresent ? 'Now' : '1 min ago');
    }
  });

  test('test_describe_last_seen_property_future_sightings_read_now', () {
    final Random random = seededRandom(97263);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DateTime now = randomPreciseMoment(random);
      final Duration ahead = _randomSpanUpToFiveDays(random);

      expect(describeLastSeen(now.add(ahead), now), 'Now');
    }
  });

  test('test_describe_device_presence_property_this_device_always_online', () {
    final Random random = seededRandom(97264);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Device device = randomDeviceRecord(random, approvedBy: null);
      final DateTime now = device.lastSeen.add(_randomAge(random));

      final String presence = describeDevicePresence(
        device: device,
        thisDeviceId: device.id,
        server: galleryAppServerStatus,
        now: now,
      );

      expect(presence, 'Online');
    }
  });

  test('test_describe_device_presence_property_offline_stays_offline', () {
    final Random random = seededRandom(97265);
    const DeviceId elsewhere = DeviceId('elsewhere');

    for (int i = 0; i < propertyIterations; i += 1) {
      final Device device = randomDeviceRecord(random, approvedBy: null);
      final DateTime now = device.lastSeen.add(_randomAge(random));
      final DateTime later = now.add(_randomAge(random).abs());

      final String presence = describeDevicePresence(
        device: device,
        thisDeviceId: elsewhere,
        server: galleryAppServerStatus,
        now: now,
      );
      final String laterPresence = describeDevicePresence(
        device: device,
        thisDeviceId: elsewhere,
        server: galleryAppServerStatus,
        now: later,
      );

      if (presence != 'Online') {
        expect(laterPresence, isNot('Online'));
        expect(presence.startsWith('Seen '), isTrue, reason: presence);
      }
    }
  });

  test('test_describe_device_presence_property_never_empty_never_now', () {
    final Random random = seededRandom(97266);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _DeviceSeenFrom seen = _randomDeviceSeenFrom(random);

      final String presence = describeDevicePresence(
        device: seen.device,
        thisDeviceId: seen.thisDeviceId,
        server: galleryAppServerStatus,
        now: seen.device.lastSeen.add(_randomAge(random)),
      );

      expect(presence.trim(), isNotEmpty);
      expect(presence.toLowerCase(), isNot(contains('now')));
    }
  });

  test('test_describe_device_presence_property_a_silent_server_is_gone', () {
    final Random random = seededRandom(97273);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _DeviceSeenFrom seen = _randomDeviceSeenFrom(random);
      final DateTime now = seen.device.lastSeen.add(_randomAge(random));

      final String presence = describeDevicePresence(
        device: seen.device,
        thisDeviceId: seen.thisDeviceId,
        server: _loseServerOn(seen.device.id),
        now: now,
      );

      final bool isThisDevice = seen.device.id == seen.thisDeviceId;
      expect(
        presence,
        isThisDevice
            ? onlineDeviceText
            : describeUnreachableDevice(seen.device, now),
      );
    }
  });

  test('test_describe_unreachable_device_property_says_when_it_was_seen', () {
    final Random random = seededRandom(97272);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Device device = randomDeviceRecord(random, approvedBy: null);
      final DateTime now = device.lastSeen.add(_randomAge(random));

      final String text = describeUnreachableDevice(device, now);
      final String presence = describeDevicePresence(
        device: device,
        thisDeviceId: const DeviceId('elsewhere'),
        server: galleryAppServerStatus,
        now: now,
      );

      expect(text, startsWith('Seen '));
      expect(presence, anyOf(onlineDeviceText, text));
    }
  });

  test('test_describe_time_left_property_never_zero_while_active', () {
    final Random random = seededRandom(97269);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DateTime now = randomPreciseMoment(random);
      final Duration left = Duration(
        microseconds: 1 + random.nextInt(Duration.microsecondsPerSecond),
      );

      final String text = describeTimeLeft(expiresAt: now.add(left), now: now);

      expect(text, isNot('Expires in 0:00'));
      expect(text, isNot('Expired'));
    }
  });

  test('test_describe_time_left_property_rounds_up_to_whole_seconds', () {
    final Random random = seededRandom(97270);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DateTime now = randomPreciseMoment(random);
      final Duration left = Duration(
        microseconds: 1 + random.nextInt(_countdownMicrosecondSpan),
      );

      final String text = describeTimeLeft(expiresAt: now.add(left), now: now);
      final int? shownSeconds = _shownCountdownSeconds(text);

      expect(shownSeconds, isNotNull, reason: text);
      expect(Duration(seconds: shownSeconds!) >= left, isTrue, reason: text);
      expect(Duration(seconds: shownSeconds - 1) < left, isTrue, reason: text);
    }
  });

  test('test_describe_time_left_property_countdown_never_goes_up', () {
    final Random random = seededRandom(97271);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DateTime now = randomPreciseMoment(random);
      final DateTime expiresAt = now.add(
        Duration(microseconds: random.nextInt(_countdownMicrosecondSpan)),
      );
      final DateTime later = now.add(
        Duration(microseconds: random.nextInt(_countdownMicrosecondSpan)),
      );

      final String text = describeTimeLeft(expiresAt: expiresAt, now: now);
      final String laterText = describeTimeLeft(
        expiresAt: expiresAt,
        now: later,
      );

      final int? shown = _shownCountdownSeconds(text);
      final int? laterShown = _shownCountdownSeconds(laterText);
      if (shown == null) {
        expect(laterText, 'Expired');
        continue;
      }
      if (laterShown != null) {
        expect(laterShown, lessThanOrEqualTo(shown));
      }
    }
  });
}
