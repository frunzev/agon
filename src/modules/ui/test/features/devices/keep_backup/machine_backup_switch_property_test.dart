import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/devices/keep_backup/machine_backup_switch.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/widgets/forms/switch_field.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/screens/runner_settings_screen_checks.dart';

final class _RecordedBackupChanges {
  final List<String> calls = <String>[];
  Completer<void> pending = Completer<void>();

  Future<void> turnOn() => _record('on');

  Future<void> turnOff() => _record('off');

  Future<void> _record(String call) {
    calls.add(call);
    pending = Completer<void>();
    return pending.future;
  }
}

Future<void> _pumpSwitch(
  WidgetTester tester,
  Random random, {
  required String deviceName,
  required bool isOn,
  required _RecordedBackupChanges changes,
}) async {
  await pumpAtRandomWidth(
    tester,
    random,
    MachineBackupSwitch(
      deviceName: deviceName,
      isOn: isOn,
      onTurnedOn: changes.turnOn,
      onTurnedOff: changes.turnOff,
    ),
  );
}

Future<_RecordedBackupChanges> _pumpAnySwitch(
  WidgetTester tester,
  Random random,
) async {
  final _RecordedBackupChanges changes = _RecordedBackupChanges();
  await _pumpSwitch(
    tester,
    random,
    deviceName: 'desktop',
    isOn: random.nextBool(),
    changes: changes,
  );
  return changes;
}

SwitchToggle _readToggle(WidgetTester tester) {
  return tester.widget<SwitchToggle>(find.byType(SwitchToggle));
}

void main() {
  testWidgets('test_change_property_one_tap_asks_once_and_waits', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(109301);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _RecordedBackupChanges changes = _RecordedBackupChanges();
      final bool isOn = random.nextBool();
      await _pumpSwitch(
        tester,
        random,
        deviceName: 'desktop-$i',
        isOn: isOn,
        changes: changes,
      );
      expect(_readToggle(tester).value, isOn);
      expect(_readToggle(tester).semanticLabel, contains('desktop-$i'));

      await tester.tap(find.byType(SwitchToggle));
      await tester.pump();
      expect(_readToggle(tester).onChanged, isNull);
      await tester.tap(find.byType(SwitchToggle), warnIfMissed: false);
      expect(changes.calls.single, isOn ? 'off' : 'on');

      changes.pending.complete();
      await tester.pump();
      expect(_readToggle(tester).onChanged, isNotNull);
    }
  });

  testWidgets('test_change_property_a_refusal_is_explained', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(109302);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _RecordedBackupChanges changes = await _pumpAnySwitch(
        tester,
        random,
      );
      await tester.tap(find.byType(SwitchToggle));

      changes.pending.completeError(PeopleFacingRefusal('refused $i'));
      await tester.pumpAndSettle();
      expect(find.textContaining('refused $i'), findsOneWidget);
      await tester.tap(find.text('Close'));
      await tester.pumpAndSettle();

      expect(_readToggle(tester).onChanged, isNotNull);
      expect(find.textContaining('refused $i'), findsNothing);
    }
  });

  testWidgets('test_change_property_an_unexplained_failure_is_not_hidden', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(109303);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _RecordedBackupChanges changes = await _pumpAnySwitch(
        tester,
        random,
      );
      final List<Object> escaped = <Object>[];
      await runZonedGuarded<Future<void>>(() async {
        await tester.tap(find.byType(SwitchToggle));
        changes.pending.completeError(FormatException('broken $i'));
        await tester.pump();
      }, (Object problem, StackTrace _) => escaped.add(problem));

      expect(escaped, <Matcher>[isA<FormatException>()]);
      expect(_readToggle(tester).onChanged, isNotNull);
    }
  });
}
