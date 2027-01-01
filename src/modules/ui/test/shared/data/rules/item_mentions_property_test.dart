import 'dart:math';

import 'package:agent_orchestration/shared/data/models/message_suggestion.dart';
import 'package:agent_orchestration/shared/data/rules/item_mentions.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _largestItemCount = 8;

List<MessageSuggestion> _randomItems(Random random) {
  final int count = random.nextInt(_largestItemCount);
  return <MessageSuggestion>[
    for (int i = 0; i < count; i += 1)
      MessageSuggestion(
        label: '${randomText(random)} ${random.nextInt(count)}',
        detail: 'Task',
      ),
  ];
}

void main() {
  test('test_find_mentions_property_offers_each_matching_name_once', () {
    final Random random = seededRandom(88051);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<MessageSuggestion> items = _randomItems(random);
      final String typedName = random.nextBool() ? '' : '${random.nextInt(9)}';
      final String before = pickOne(random, <String>['', 'Retry ', 'a\n']);

      final List<String> offered = <String>[
        for (final MessageSuggestion mention in findMentions(
          typedText: '$before@$typedName',
          mentionable: items,
        ))
          mention.label,
      ];

      expect(offered.toSet(), <String>{
        for (final MessageSuggestion item in items)
          if (item.label.contains(typedName)) item.label,
      });
      expect(offered.toSet(), hasLength(offered.length));
    }
  });

  test('test_find_mentions_property_other_text_offers_nothing', () {
    final Random random = seededRandom(88052);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<MessageSuggestion> items = _randomItems(random);
      final String name = 'name${random.nextInt(9)}';

      for (final String typedText in <String>[
        '',
        name,
        '$name@$name',
        '@$name ',
      ]) {
        expect(
          findMentions(typedText: typedText, mentionable: items),
          isEmpty,
        );
      }
    }
  });

  test('test_write_mention_property_keeps_the_text_before_it', () {
    final Random random = seededRandom(88053);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String before = '${randomText(random)} ';
      final String name = randomText(random);
      final String typed = pickOne(random, <String>[
        '',
        'typed',
        '@',
        'ana@',
        '@types/no',
      ]);

      expect(
        writeMention(typedText: '$before@$typed', name: name),
        '$before@$name ',
      );
    }
  });
}
