import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/data/secret_store.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/memory_secret_store.dart';
import '../../support/random_inputs.dart';

const int _longestChoiceRow = 8;
const int _mostHops = 5;

final class SlowSecretStore implements SecretStore {
  SlowSecretStore(this._random);

  final Random _random;
  final MemorySecretStore memory = MemorySecretStore();

  @override
  Future<String?> readSecret(String name) => memory.readSecret(name);

  @override
  Future<void> writeSecret({
    required String name,
    required String value,
  }) async {
    final int hopCount = _random.nextInt(_mostHops);
    for (int i = 0; i < hopCount; i += 1) {
      await Future<void>.value();
    }
    await memory.writeSecret(name: name, value: value);
  }
}

final class BrokenSecretStore implements SecretStore {
  BrokenSecretStore(this._problem);

  final Object _problem;

  @override
  Future<String?> readSecret(String name) => Future<String?>.error(_problem);

  @override
  Future<void> writeSecret({required String name, required String value}) {
    return Future<void>.error(_problem);
  }
}

DesktopQuestion _randomQuestion(Random random) {
  return DesktopQuestion(
    title: randomText(random),
    detail: randomText(random),
    place: randomText(random),
  );
}

void main() {
  test(
    'test_load_property_only_the_saved_choice_of_the_user_allows',
    () async {
      final Random random = seededRandom(7101);
      for (int i = 0; i < propertyIterations; i += 1) {
        final MemorySecretStore store = MemorySecretStore();
        expect((await DesktopControl.load(store)).isAllowed, isFalse);

        store.secrets[desktopControlSecretName] = pickOne(random, <String>[
          randomText(random),
          'true',
          '1',
          ' allowed',
          'ALLOWED',
          forbiddenSecret,
        ]);
        expect((await DesktopControl.load(store)).isAllowed, isFalse);
      }
    },
  );

  test('test_load_property_an_unreadable_store_means_off', () async {
    final Random random = seededRandom(7102);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String problem = randomText(random);
      final BrokenSecretStore store = BrokenSecretStore(
        random.nextBool() ? Exception(problem) : StateError(problem),
      );
      final DesktopControl control = await DesktopControl.load(store);

      expect(control.isAllowed, isFalse);
      await expectLater(control.allow(), throwsA(anything));
      expect(control.isAllowed, isFalse);
    }
  });

  test('test_allow_property_the_newest_choice_wins_and_is_saved', () async {
    final Random random = seededRandom(7103);
    for (int i = 0; i < propertyIterations; i += 1) {
      final SlowSecretStore store = SlowSecretStore(random);
      final DesktopControl control = await DesktopControl.load(store);
      final List<Future<void>> choices = <Future<void>>[];
      bool isAllowedLast = false;

      final int choiceCount = 1 + random.nextInt(_longestChoiceRow);
      for (int choice = 0; choice < choiceCount; choice += 1) {
        isAllowedLast = random.nextBool();
        choices.add(isAllowedLast ? control.allow() : control.forbid());
        if (!isAllowedLast) {
          expect(control.isAllowed, isFalse);
        }
        await Future<void>.value();
      }
      await Future.wait(choices);

      expect(control.isAllowed, isAllowedLast);
      expect((await DesktopControl.load(store)).isAllowed, isAllowedLast);
    }
  });

  test('test_forbid_property_it_is_off_even_when_saving_fails', () async {
    final Random random = seededRandom(7104);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopControl control = await DesktopControl.load(
        BrokenSecretStore(Exception(randomText(random))),
      );

      await expectLater(control.forbid(), throwsException);
      expect(control.isAllowed, isFalse);
    }
  });

  test('test_turn_private_on_property_only_the_user_ends_it', () async {
    final Random random = seededRandom(7105);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopControl control = await DesktopControl.load(
        MemorySecretStore(),
      );
      bool isTurnedPrivate = false;
      bool isAtSecretField = false;

      for (int act = 0; act < propertyIterations; act += 1) {
        switch (random.nextInt(4)) {
          case 0:
            control.turnPrivateOn();
            isTurnedPrivate = true;
          case 1:
            control.turnPrivateOff();
            isTurnedPrivate = false;
          case 2:
            control.enterSecretField();
            isAtSecretField = true;
          default:
            control.leaveSecretField();
            isAtSecretField = false;
        }
        expect(control.isPrivate, isTurnedPrivate || isAtSecretField);
        expect(control.isAtSecretField, isAtSecretField);
      }
    }
  });

  test('test_approve_property_an_older_question_changes_nothing', () async {
    final Random random = seededRandom(7106);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopControl control = await DesktopControl.load(
        MemorySecretStore(),
      );
      final DesktopQuestion older = _randomQuestion(random);
      final DesktopQuestion newer = DesktopQuestion(
        title: older.title,
        detail: older.detail,
        place: older.place,
      );
      final Future<DesktopAnswer> olderAnswer = control.ask(older);
      final Future<DesktopAnswer> newerAnswer = control.ask(newer);
      expect(await olderAnswer, DesktopAnswer.withdrawn);

      control.approve(older);
      control.deny(older);
      expect(control.openQuestion, same(newer));

      final bool isApproved = random.nextBool();
      isApproved ? control.approve(newer) : control.deny(newer);
      expect(control.openQuestion, isNull);
      expect(
        await newerAnswer,
        isApproved ? DesktopAnswer.approved : DesktopAnswer.denied,
      );
    }
  });

  test('test_withdraw_question_property_private_and_off_close_it', () async {
    final Random random = seededRandom(7107);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopControl control = await DesktopControl.load(
        MemorySecretStore(),
      );
      final Future<DesktopAnswer> answer = control.ask(
        _randomQuestion(random),
      );
      switch (random.nextInt(4)) {
        case 0:
          control.turnPrivateOn();
        case 1:
          control.enterSecretField();
        case 2:
          unawaited(control.forbid());
        default:
          control.withdrawQuestion();
      }

      expect(control.openQuestion, isNull);
      expect(await answer, DesktopAnswer.withdrawn);
    }
  });

  test('test_equals_property_same_words_make_the_same_question', () {
    final Random random = seededRandom(7108);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopQuestion question = _randomQuestion(random);
      final DesktopQuestion copy = DesktopQuestion(
        title: question.title,
        detail: question.detail,
        place: question.place,
      );
      final DesktopQuestion elsewhere = DesktopQuestion(
        title: question.title,
        detail: question.detail,
        place: '${question.place}!',
      );

      expect(copy, question);
      expect(copy.hashCode, question.hashCode);
      expect(elsewhere, isNot(question));
    }
  });
}
