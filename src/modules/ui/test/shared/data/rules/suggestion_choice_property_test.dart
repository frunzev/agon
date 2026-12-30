import 'dart:math';

import 'package:agent_orchestration/shared/data/models/message_suggestion.dart';
import 'package:agent_orchestration/shared/data/rules/suggestion_choice.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _mostSuggestions = 6;

void main() {
  test('test_find_selected_suggestion_property_is_always_an_offered_one', () {
    final Random random = seededRandom(91011);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<MessageSuggestion> all = <MessageSuggestion>[
        for (int j = 0; j < _mostSuggestions; j += 1)
          MessageSuggestion(label: '/command-$j', detail: null),
      ];
      final List<MessageSuggestion> offered = all.sublist(
        random.nextInt(_mostSuggestions + 1),
      );
      final MessageSuggestion pointed = pickOne(random, all);
      final MessageSuggestion typed = pickOne(random, all);

      final MessageSuggestion? selected = findSelectedSuggestion(
        suggestions: offered,
        pointed: pointed,
        typedText: typed.label,
      );

      if (offered.contains(pointed)) {
        expect(selected, pointed);
      } else if (offered.contains(typed)) {
        expect(selected, typed);
      } else {
        expect(selected, offered.firstOrNull);
      }
    }
  });
}
