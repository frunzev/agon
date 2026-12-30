import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_pairing.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/refused_action_properties.dart';
import 'support/random_devices_page.dart';

const String _pairLabel = 'Pair a device';
const int _mostMinutesAway = 30;

AppDependencies _withPairingSession(
  AppDependencies base,
  PairingSession? session,
) {
  return replaceRepositories(
    base,
    pairingRepository: FakePairingRepository(
      session: session,
      request: null,
      clock: base.clock,
      deviceRepository: base.deviceRepository as FakeDeviceRepository,
      joinOutcome: galleryPairingOutcome,
    ),
  );
}

PairingSession _sessionEndingIn(Random random, DateTime end) {
  return PairingSession(
    code: 'CODE-${random.nextInt(1 << 20)}',
    serverAddress: galleryPairingSession.serverAddress,
    expiresAt: end,
  );
}

Duration _randomMinutes(Random random) {
  return Duration(minutes: 1 + random.nextInt(_mostMinutesAway));
}

Future<AppNavigation> _pressPair(
  WidgetTester tester,
  Random random,
  AppDependencies dependencies,
) async {
  final AppNavigation navigation = await pumpDevicesPage(
    tester,
    random: random,
    dependencies: dependencies,
  );
  await tapButtonLabelled(tester, _pairLabel);
  return navigation;
}

void main() {
  testWidgets('test_show_pairing_code_property_starts_a_code_if_none_shows', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73401);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = _withPairingSession(
        buildRandomDevicesDependencies(random),
        null,
      );

      final AppNavigation navigation = await _pressPair(
        tester,
        random,
        dependencies,
      );

      expect(dependencies.pairingRepository.findActiveSession(), isNotNull);
      expect(navigation.currentRoute, const PairingCodeRoute());
    }
  });

  testWidgets('test_show_pairing_code_property_keeps_the_showing_code', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73402);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies base = buildRandomDevicesDependencies(random);
      final DateTime end = base.clock.now().add(_randomMinutes(random));
      final PairingSession showing = _sessionEndingIn(random, end);
      final AppDependencies dependencies = _withPairingSession(base, showing);

      final AppNavigation navigation = await _pressPair(
        tester,
        random,
        dependencies,
      );

      final PairingSession? active = dependencies.pairingRepository
          .findActiveSession();
      expect(active?.code, showing.code);
      expect(navigation.currentRoute, const PairingCodeRoute());
    }
  });

  testWidgets('test_show_pairing_code_property_replaces_an_expired_code', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73403);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies base = buildRandomDevicesDependencies(random);
      final DateTime now = base.clock.now();
      final PairingSession expired = _sessionEndingIn(
        random,
        now.subtract(_randomMinutes(random)),
      );
      final AppDependencies dependencies = _withPairingSession(base, expired);

      await _pressPair(tester, random, dependencies);

      final PairingSession? active = dependencies.pairingRepository
          .findActiveSession();
      expect(active, isNotNull);
      expect(active!.expiresAt.isAfter(now), isTrue);
      expect(active.code, isNot(expired.code));
    }
  });
}
