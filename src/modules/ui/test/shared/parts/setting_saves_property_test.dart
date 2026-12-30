import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/parts/setting_saves.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/screens/out_of_order_saves.dart';

const int _stepCount = 12;
const int _mostDroppedChoices = 5;
const String _storedChoice = 'stored';
const String _refusal = 'Nobody may change this';

final class _QuickChoices {
  _QuickChoices(Random random) : held = OutOfOrderSaves(random);

  final OutOfOrderSaves held;
  final List<String> chosen = <String>[];
  final List<String> sent = <String>[];
  int changeCount = 0;
  late final SettingSaves<String> saves = SettingSaves<String>(
    onChanged: () => changeCount += 1,
  );

  Future<void> choose() {
    final String name = 'choice ${chosen.length}';
    chosen.add(name);
    return saves.save(name, _send);
  }

  Future<void> chooseOrRelease() async {
    if (held.waitingCount == 0 || held.random.nextBool()) {
      unawaited(choose());
    } else {
      held.releaseRandomSave();
    }
    await pumpEventQueue();
  }

  Future<void> _send(String choice) {
    expect(choice, chosen.last);
    sent.add(choice);
    return held.holdSave(() async {});
  }
}

Future<bool> _isRefused(Future<void> action) async {
  try {
    await action;
  } on Object catch (problem) {
    if (problem is! PeopleFacingRefusal) {
      rethrow;
    }
    return true;
  }
  return false;
}

void main() {
  test('test_save_property_only_the_newest_choice_goes_out_next', () async {
    final Random random = seededRandom(1270701);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _QuickChoices quick = _QuickChoices(random);
      for (int step = 0; step < _stepCount; step += 1) {
        await quick.chooseOrRelease();
        expect(quick.held.waitingCount, lessThan(2));
      }

      while (quick.held.waitingCount > 0) {
        quick.held.releaseRandomSave();
        await pumpEventQueue();
      }

      expect(quick.sent.last, quick.chosen.last);
      expect(quick.sent.toSet(), hasLength(quick.sent.length));
    }
  });

  test('test_save_property_a_refusal_drops_the_waiting_choices', () async {
    final Random random = seededRandom(1270704);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _QuickChoices quick = _QuickChoices(random);
      final Future<bool> isRefused = _isRefused(quick.choose());
      final int droppedCount = random.nextInt(_mostDroppedChoices + 1);
      for (int count = 0; count < droppedCount; count += 1) {
        await quick.choose();
      }

      quick.held.refuseRandomSave(_refusal);

      expect(await isRefused, isTrue);
      expect(quick.sent, <String>[quick.chosen.first]);
      expect(quick.saves.isSaving, isFalse);
    }
  });

  test(
    'test_find_latest_property_the_last_choice_until_its_save_ends',
    () async {
      final Random random = seededRandom(1270702);

      for (int i = 0; i < propertyIterations; i += 1) {
        final _QuickChoices quick = _QuickChoices(random);
        String shown = _storedChoice;

        for (int step = 0; step < _stepCount; step += 1) {
          final int earlierChangeCount = quick.changeCount;
          await quick.chooseOrRelease();

          final String latest = quick.saves.findLatest(_storedChoice);
          final bool isOneOut = quick.held.waitingCount > 0;
          expect(latest, isOneOut ? quick.chosen.last : _storedChoice);
          expect(quick.changeCount > earlierChangeCount, latest != shown);
          shown = latest;
        }
      }
    },
  );

  test('test_wait_until_saved_property_ends_like_the_last_save', () async {
    final Random random = seededRandom(1270703);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _QuickChoices quick = _QuickChoices(random);
      final Future<bool> isSaveRefused = _isRefused(quick.choose());
      bool isWaiting = true;
      final Future<bool> isWaitRefused = _isRefused(
        quick.saves.waitUntilSaved().whenComplete(() => isWaiting = false),
      );
      if (random.nextBool()) {
        await quick.choose();
      }

      bool isRefused = false;
      while (quick.held.waitingCount > 0) {
        expect(isWaiting, isTrue);
        isRefused = random.nextBool();
        if (isRefused) {
          quick.held.refuseRandomSave(_refusal);
        } else {
          quick.held.releaseRandomSave();
        }
        await pumpEventQueue();
      }

      expect(isWaiting, isFalse);
      expect(await isSaveRefused, isRefused);
      expect(await isWaitRefused, isRefused);
      expect(await _isRefused(quick.saves.waitUntilSaved()), isFalse);
    }
  });
}
