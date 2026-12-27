import 'dart:math';

import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/screens/shared/setting_saves.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../support/out_of_order_saves.dart';

const int _mostChoices = 6;
const String _storedChoice = 'stored';

typedef _QuickChoice = ({String name, bool isRefused});

final class _SentChoices {
  _SentChoices(Random random) : _held = OutOfOrderSaves(random);

  final OutOfOrderSaves _held;
  final List<String> names = <String>[];
  int changeCount = 0;
  late final SettingSaves<String> saves = SettingSaves<String>(
    onChanged: () => changeCount += 1,
  );

  int get waitingCount => _held.waitingCount;

  void releaseSave() => _held.releaseRandomSave();

  Future<bool> isSaved(_QuickChoice choice) async {
    try {
      await saves.save(
        choice.name,
        (String sent) => _held.holdSave(() => _store(sent, choice.isRefused)),
      );
    } on Object catch (problem) {
      if (problem is! PeopleFacingRefusal) {
        rethrow;
      }
      return false;
    }
    return true;
  }

  Future<void> _store(String sent, bool isRefused) async {
    names.add(sent);
    if (isRefused) {
      throw PeopleFacingRefusal(sent);
    }
  }
}

List<_QuickChoice> _randomChoices(Random random) {
  final int count = 1 + random.nextInt(_mostChoices);
  return <_QuickChoice>[
    for (int i = 0; i < count; i += 1)
      (name: 'choice $i', isRefused: random.nextBool()),
  ];
}

void main() {
  test('test_save_property_choices_go_out_in_order_one_at_a_time', () async {
    final Random random = seededRandom(1270701);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<_QuickChoice> choices = _randomChoices(random);
      final _SentChoices sent = _SentChoices(random);
      final Future<List<bool>> outcomes = Future.wait(<Future<bool>>[
        for (final _QuickChoice choice in choices) sent.isSaved(choice),
      ]);
      await pumpEventQueue();

      for (final _QuickChoice _ in choices) {
        expect(sent.waitingCount, 1);
        sent.releaseSave();
        await pumpEventQueue();
      }

      expect(sent.waitingCount, 0);
      expect(sent.names, <String>[
        for (final _QuickChoice choice in choices) choice.name,
      ]);
      expect(await outcomes, <bool>[
        for (final _QuickChoice choice in choices) !choice.isRefused,
      ]);
    }
  });

  test(
    'test_find_latest_property_the_last_choice_until_its_save_ends',
    () async {
      final Random random = seededRandom(1270702);

      for (int i = 0; i < propertyIterations; i += 1) {
        final List<_QuickChoice> choices = _randomChoices(random);
        final _SentChoices sent = _SentChoices(random);
        final List<Future<bool>> outcomes = <Future<bool>>[];
        for (final _QuickChoice choice in choices) {
          outcomes.add(sent.isSaved(choice));
          expect(sent.saves.findLatest(_storedChoice), choice.name);
        }
        await pumpEventQueue();

        for (final _QuickChoice _ in choices) {
          expect(sent.saves.findLatest(_storedChoice), choices.last.name);
          expect(sent.changeCount, choices.length);
          sent.releaseSave();
          await pumpEventQueue();
        }

        expect(sent.saves.findLatest(_storedChoice), _storedChoice);
        expect(sent.changeCount, choices.length + 1);
        await Future.wait(outcomes);
      }
    },
  );
}
