import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/random_app_server_refusals.dart';
import '../../support/random_inputs.dart';
import '../bridge/support/hostile_texts.dart';

const List<String> _sentences = <String>[
  'the task is already running',
  'could not reach the app server',
  'a device cannot revoke itself',
  'this device has no account yet',
  'only a client device can do this',
  'no pairing request from this device is waiting',
  'another device already joined with this code',
  'its folder leads out of the task',
];
const List<String> _textsWithNameFirst = <String>[
  '"notes" is a folder, not a file',
  'docs/plan.md is not on this branch',
  '~/projects/app is not a git repository',
  'src is a folder, not a file',
  'theme-colors is not on this branch',
  'git cannot find the object',
  '404 is not the address of a project',
];

String _randomRefusal(Random random) {
  final String start = pickOne(random, <String>[
    ..._sentences,
    ..._textsWithNameFirst,
    randomText(random),
  ]);
  return '$start${randomHostileText(random)}.';
}

void main() {
  test('test_describe_problem_for_people_property_a_sentence_begins_with_a_'
      'capital_letter', () {
    final Random random = seededRandom(930501);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String sentence =
          '${pickOne(random, _sentences)}${randomHostileText(random)}';

      final String shown = describeRefusalAsShown(sentence);

      expect(shown[0], sentence[0].toUpperCase());
    }
  });

  test('test_describe_problem_for_people_property_a_name_at_the_beginning_'
      'stays', () {
    final Random random = seededRandom(930502);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String name = pickOne(random, _textsWithNameFirst);
      final String text = '$name${randomHostileText(random)}';

      expect(describeRefusalAsShown(text), text);
    }
  });

  test('test_describe_problem_for_people_property_keeps_every_other_'
      'character', () {
    final Random random = seededRandom(930503);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String text = _randomRefusal(random);

      final String shown = describeRefusalAsShown(text);

      expect(shown.substring(1), text.substring(1));
      expect(shown.toLowerCase(), text.toLowerCase());
    }
  });

  test('test_describe_problem_for_people_property_a_second_pass_changes_'
      'nothing', () {
    final Random random = seededRandom(930504);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String shown = describeRefusalAsShown(_randomRefusal(random));

      expect(describeRefusalAsShown(shown), shown);
    }
  });
}
