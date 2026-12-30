import 'dart:math';

import 'package:agent_orchestration/shared/desktop/desktop_keys.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question_writing.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/label_judging.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/step_judging.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:agent_orchestration/shared/desktop/typing_parts.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/random_desktop_steps.dart';

const List<String> _harmlessPlaces = <String>['Flights', 'Map', 'Inbox'];

String _mixCase(Random random, String text) {
  return <String>[
    for (final String letter in text.split(''))
      if (random.nextBool()) letter.toUpperCase() else letter.toLowerCase(),
  ].join();
}

ScreenElement _labelled(Random random, String label) {
  return buildElement(
    application: pickOne(random, applicationNames),
    label: label,
  );
}

ScreenElement _inBrowser(String label) {
  return buildElement(application: 'Chrome', label: label);
}

Click _clickFor(Random random, StepPurpose purpose) {
  return Click(point: randomPlace(random), purpose: purpose);
}

void main() {
  test('test_judge_element_property_setting_apps_always_ask', () {
    final Random random = seededRandom(7202);
    for (int i = 0; i < propertyIterations; i += 1) {
      final ScreenElement element = buildElement(
        application: _mixCase(random, 'system settings'),
        label: pickOne(random, ordinaryLabels),
      );

      expect(judgeElement(element), StepPurpose.changeSetting);
    }
  });

  test('test_judge_pressed_element_property_doubt_asks', () {
    final Random random = seededRandom(7203);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String unreadable = pickOne(random, <String>[
        '',
        '   ',
        '\nFlights',
        'Оплатить',
        '支付',
        'Fli\u{200b}ghts',
        '👍',
      ]);
      final String readable = pickOne(random, ordinaryLabels);

      expect(
        judgePressedElement(_labelled(random, unreadable)),
        StepPurpose.unclear,
      );
      expect(
        judgePressedElement(_labelled(random, '$readable…')),
        StepPurpose.ordinary,
      );
    }
  });

  test('test_is_secret_field_property_card_and_password_fields', () {
    final Random random = seededRandom(7204);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String cardLabel = _mixCase(
        random,
        pickOne(random, paymentFieldLabels),
      );

      expect(isSecretField(randomSecretElement(random)), isTrue);
      expect(isSecretField(_labelled(random, 'Your $cardLabel')), isTrue);
      expect(isSecretField(randomOrdinaryElement(random)), isFalse);
    }
  });

  test('test_is_search_field_property_only_the_own_label_counts', () {
    final Random random = seededRandom(7205);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String search = _mixCase(random, 'search');
      final String other = pickOne(random, _harmlessPlaces);

      expect(isSearchField(_inBrowser('$search\n$other')), isTrue);
      expect(isSearchField(_inBrowser('$other\n$search')), isFalse);
      expect(readOwnLabel(_inBrowser(' $other \n$search')), other);
    }
  });

  test('test_judge_step_property_a_named_purpose_always_asks', () {
    final Random random = seededRandom(7206);
    for (int i = 0; i < propertyIterations; i += 1) {
      final StepPurpose purpose = pickOne(random, StepPurpose.values);
      final StepPurpose judged = judgeStep(
        randomStep(random, purpose),
        randomElement(random),
      );

      if (purpose != StepPurpose.ordinary) {
        expect(judged, isNot(StepPurpose.ordinary));
      }
    }
  });

  test('test_judge_step_property_the_label_beats_a_wrong_purpose', () {
    final Random random = seededRandom(7207);
    for (int i = 0; i < propertyIterations; i += 1) {
      final StepPurpose claimed = pickOne(random, StepPurpose.values);

      expect(
        judgeStep(_clickFor(random, claimed), _labelled(random, 'Pay now')),
        StepPurpose.pay,
      );
    }
  });

  test('test_judge_step_property_only_harmless_keys_pass', () {
    final Random random = seededRandom(7208);
    for (int i = 0; i < propertyIterations; i += 1) {
      final ScreenElement field = _labelled(random, 'Notes');
      final StepPurpose harmless = judgeStep(
        PressKeys(
          keys: pickOne(random, ordinaryKeys),
          purpose: StepPurpose.ordinary,
        ),
        field,
      );
      final StepPurpose risky = judgeStep(
        PressKeys(
          keys: <String>[
            ...pickOne(random, sensitiveKeys),
            if (random.nextBool()) 'shift',
          ],
          purpose: StepPurpose.ordinary,
        ),
        field,
      );

      expect(harmless, StepPurpose.ordinary);
      expect(risky, isNot(StepPurpose.ordinary));
    }
  });

  test('test_judge_step_property_space_is_judged_like_a_click', () {
    final Random random = seededRandom(7214);
    for (int i = 0; i < propertyIterations; i += 1) {
      final StepPurpose purpose = pickOne(random, StepPurpose.values);
      final ScreenElement? target = randomElement(random);

      expect(
        judgeStep(
          PressKeys(keys: const <String>[spaceKey], purpose: purpose),
          target,
        ),
        judgeStep(_clickFor(random, purpose), target),
      );
    }
  });

  test('test_judge_step_property_a_line_break_asks_outside_a_search', () {
    final Random random = seededRandom(7209);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String lineBreak = pickOne(random, <String>[
        '\n',
        '\r',
        '\u{2028}',
      ]);
      final TypeText typing = TypeText(
        text: '${randomTypedText(random)}$lineBreak',
        purpose: StepPurpose.ordinary,
      );
      final String search = pickOne(random, searchLabels);

      expect(
        judgeStep(typing, _labelled(random, 'Notes')),
        StepPurpose.unclear,
      );
      expect(judgeStep(typing, _inBrowser(search)), StepPurpose.ordinary);
    }
  });

  test('test_write_desktop_question_property_shows_what_and_where', () {
    final Random random = seededRandom(7210);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopStep step = randomStep(random, StepPurpose.send);
      final ScreenElement target = randomOrdinaryElement(random);
      final DesktopQuestion question = writeDesktopQuestion(step, target)!;

      expect(question.title, StepPurpose.send.questionTitle);
      expect(question.detail, startsWith(describeDesktopStep(step)));
      expect(question.detail, contains(readOwnLabel(target)));
      expect(question.detail, endsWith('in ${target.application}'));
      expect(question.place, '${target.application}\n${target.label}');
      expect(
        writeDesktopQuestion(
          randomStep(random, StepPurpose.ordinary),
          randomOrdinaryElement(random),
        ),
        isNull,
      );
    }
  });

  test('test_describe_desktop_activity_property_names_what_and_where', () {
    final Random random = seededRandom(7220);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopStep step = randomStep(random, StepPurpose.ordinary);
      final ScreenElement target = randomOrdinaryElement(random);
      final String activity = describeDesktopActivity(step, target);

      expect(activity, startsWith(describeDesktopActivity(step, null)));
      expect(activity, contains('“${readOwnLabel(target)}”'));
      expect(activity, endsWith('in ${target.application}'));
    }
  });

  test('test_describe_desktop_step_property_names_everything_it_does', () {
    final Random random = seededRandom(7211);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopStep step = randomStep(random, StepPurpose.ordinary);
      final String description = describeDesktopStep(step);

      switch (step) {
        case OpenApplication(:final String name):
          expect(description, contains(name));
        case TypeText(:final String text):
          expect(description, contains(text));
        case PressKeys(:final List<String> keys):
          expect(keys.every(description.contains), isTrue);
        case MovePointer() || Click() || Scroll():
          expect(description, isNotEmpty);
      }
    }
  });

  test('test_split_into_typing_parts_property_loses_nothing', () {
    final Random random = seededRandom(7212);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String text = randomTypedText(random);
      final List<String> parts = splitIntoTypingParts(text);

      expect(parts.join(), text);
      for (final String part in parts) {
        expect(part, isNotEmpty);
        expect(splitIntoTypingParts(part), <String>[part]);
      }
    }
    expect(splitIntoTypingParts(''), isEmpty);
  });

  test('test_is_known_key_property_only_the_agreed_names', () {
    final Random random = seededRandom(7213);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> keys = pickOne(random, <List<String>>[
        ...ordinaryKeys,
        ...sensitiveKeys,
      ]);

      expect(keys.every(isKnownKey), isTrue);
      expect(isKnownKey('${keys.last} '), isFalse);
      expect(isKnownKey(keys.last.toUpperCase()), isFalse);
    }
  });
}
