import 'dart:math';

import 'package:agent_orchestration/shared/data/models/message_suggestion.dart';
import 'package:agent_orchestration/shared/data/rules/slash_commands.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const List<String> _commandPool = <String>[
  'review',
  'release',
  'resume',
  'compact',
  'context',
  'clear',
  'café',
];
const List<String> _whiteSpaces = <String>[' ', '\n', '\t'];

List<String> _randomCommands(Random random) {
  return <String>[
    for (final String command in _commandPool)
      if (random.nextBool()) command,
  ]..shuffle(random);
}

String _randomTypedStart(Random random) {
  final String command = '/${pickOne(random, _commandPool)}';
  return command.substring(0, 1 + random.nextInt(command.length));
}

void main() {
  test('test_find_slash_commands_property_offers_what_the_text_starts', () {
    final Random random = seededRandom(88031);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> commands = _randomCommands(random);
      final String typedText = _randomTypedStart(random);

      final List<String> offered = <String>[
        for (final MessageSuggestion suggestion in findSlashCommands(
          typedText: typedText,
          commands: commands,
        ))
          suggestion.label,
      ];

      final List<String> leftOut = <String>[
        for (final String command in commands)
          if (!offered.contains('/$command')) '/$command',
      ];
      expect(offered, everyElement(startsWith(typedText)));
      expect(leftOut, everyElement(isNot(startsWith(typedText))));
      expect(offered, <String>[
        for (final String command in commands)
          if (!leftOut.contains('/$command')) '/$command',
      ]);
    }
  });

  test('test_find_slash_commands_property_offers_each_command_once', () {
    final Random random = seededRandom(88033);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> commands = _randomCommands(random);
      final String typedText = _randomTypedStart(random);

      expect(
        findSlashCommands(
          typedText: typedText,
          commands: <String>[...commands, ...commands],
        ),
        findSlashCommands(typedText: typedText, commands: commands),
      );
    }
  });

  test('test_find_slash_commands_property_details_known_commands_only', () {
    final Random random = seededRandom(88034);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String known = pickOne(random, knownCommandDetails.keys.toList());
      final List<MessageSuggestion> offered = findSlashCommands(
        typedText: '/',
        commands: <String>[known, 'own-$known'],
      );

      expect(offered, <MessageSuggestion>[
        MessageSuggestion(
          label: '/$known',
          detail: knownCommandDetails[known],
        ),
        MessageSuggestion(label: '/own-$known', detail: null),
      ]);
    }
  });

  test('test_find_slash_commands_property_other_text_offers_nothing', () {
    final Random random = seededRandom(88032);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> commands = _randomCommands(random);
      final String typedStart = _randomTypedStart(random);
      final List<String> otherTexts = <String>[
        '',
        'x$typedStart',
        ' $typedStart',
        '$typedStart${pickOne(random, _whiteSpaces)}',
        '$typedStart${pickOne(random, _whiteSpaces)}${randomText(random)}',
      ];

      for (final String typedText in otherTexts) {
        expect(
          findSlashCommands(typedText: typedText, commands: commands),
          isEmpty,
        );
      }
    }
  });
}
