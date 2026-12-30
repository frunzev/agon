import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/tag_suggestions.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';

const List<String> _skillNames = <String>[
  'ios-release',
  'code-review',
  'git-cleanup',
  'write-tests',
];

void main() {
  test('test_find_tag_suggestions_property_never_offers_chosen_tags', () {
    final Random random = seededRandom(2304);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> chosen = <String>[
        for (final String name in _skillNames)
          if (random.nextBool()) name,
      ];
      final String typed = random.nextBool()
          ? randomText(random)
          : pickOne(random, _skillNames).substring(0, 3);
      final List<String> offered = findTagSuggestions(
        suggestions: _skillNames,
        chosenTags: chosen,
        typedText: typed,
      );

      for (final String suggestion in offered) {
        expect(chosen.contains(suggestion), isFalse);
        expect(
          suggestion.toLowerCase().contains(typed.trim().toLowerCase()),
          isTrue,
        );
      }
    }
  });

  test('test_match_tag_suggestion_property_exact_unchosen_match_only', () {
    final Random random = seededRandom(2305);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String name = pickOne(random, _skillNames);
      final bool isChosen = random.nextBool();
      final String? match = matchTagSuggestion(
        suggestions: _skillNames,
        chosenTags: isChosen ? <String>[name] : const <String>[],
        typedText: random.nextBool() ? name.toUpperCase() : ' $name ',
      );

      expect(match, isChosen ? isNull : name);
      expect(
        matchTagSuggestion(
          suggestions: _skillNames,
          chosenTags: const <String>[],
          typedText: '${randomText(random)}#',
        ),
        isNull,
      );
    }
  });
}
