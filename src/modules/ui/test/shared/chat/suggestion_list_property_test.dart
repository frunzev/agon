import 'dart:math';

import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/chat/suggestion_list.dart';
import 'package:agent_orchestration/shared/data/models/message_suggestion.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/chat_composer_harness.dart';
import '../../support/message_keys.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import 'support/scripted_message_sends.dart';

const int _largestCommandCount = 30;
const int _largestMoveCount = 8;
const double _pixelTolerance = 0.5;

List<String> _randomCommandNames(Random random) {
  final int count = 1 + random.nextInt(_largestCommandCount);
  return <String>[
    for (int index = 0; index < count; index += 1) 'command-$index',
  ];
}

Finder _findSelectedOptions() {
  return find.descendant(
    of: find.byType(SuggestionList),
    matching: find.byWidgetPredicate(
      (Widget widget) =>
          widget is Semantics && (widget.properties.selected ?? false),
    ),
  );
}

Future<void> _pumpList(
  WidgetTester tester, {
  required double width,
  required List<String> commands,
  required String selectedCommand,
  required ValueChanged<MessageSuggestion> onChosen,
}) {
  return pumpScrollableAtWidth(
    tester,
    width: width,
    child: SuggestionList(
      suggestions: <MessageSuggestion>[
        for (final String command in commands)
          MessageSuggestion(label: command, detail: 'About $command'),
      ],
      selected: MessageSuggestion(
        label: selectedCommand,
        detail: 'About $selectedCommand',
      ),
      onChosen: onChosen,
    ),
  );
}

Future<ScriptedMessageSends> _pumpComposer(
  WidgetTester tester,
  List<String> commandNames,
) async {
  final ScriptedMessageSends sends = ScriptedMessageSends();
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableOnPlatform(
    tester,
    width: desktopWidth,
    platform: desktopPlatform,
    child: ChatComposer(onSend: sends.send, slashCommands: commandNames),
  );
  return sends;
}

typedef _CommandScene = ({String command, ScriptedMessageSends sends});

Future<_CommandScene> _pumpRandomCommands(
  WidgetTester tester,
  Random random,
) async {
  final List<String> commandNames = _randomCommandNames(random);
  final ScriptedMessageSends sends = await _pumpComposer(tester, commandNames);
  return (command: '/${pickOne(random, commandNames)}', sends: sends);
}

String _readSelectedCommand(WidgetTester tester) {
  return tester
      .widget<SuggestionList>(find.byType(SuggestionList))
      .selected
      .label;
}

void main() {
  testWidgets('test_suggestion_list_property_reveals_the_selected_one', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88401);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomWidth(
        random,
        least: narrowestWidth,
        most: widestWidth,
      );
      final List<String> commands = <String>[
        for (final String name in _randomCommandNames(random)) '/$name',
      ];
      final List<MessageSuggestion> chosen = <MessageSuggestion>[];
      await _pumpList(
        tester,
        width: width,
        commands: commands,
        selectedCommand: commands.first,
        onChosen: chosen.add,
      );
      final String selected = pickOne(random, commands);
      await _pumpList(
        tester,
        width: width,
        commands: commands,
        selectedCommand: selected,
        onChosen: chosen.add,
      );

      final Finder option = _findSelectedOptions();
      expect(option, findsOneWidget);
      expect(
        find.descendant(of: option, matching: find.text(selected)),
        findsOneWidget,
      );
      final Rect list = tester.getRect(find.byType(SuggestionList));
      final Rect shown = tester.getRect(option);
      expect(shown.top, greaterThanOrEqualTo(list.top - _pixelTolerance));
      expect(shown.bottom, lessThanOrEqualTo(list.bottom + _pixelTolerance));

      await tester.tap(find.text(selected));
      expect(chosen.single.label, selected);
      expect(find.text('About $selected'), findsOneWidget);
    }
  });

  testWidgets('test_chat_composer_property_arrows_walk_round_the_commands', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88402);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<String> commandNames = _randomCommandNames(random);
      final ScriptedMessageSends sends = await _pumpComposer(
        tester,
        commandNames,
      );
      await tester.enterText(findComposerField(), '/');
      await tester.pump();
      int position = 0;
      expect(_readSelectedCommand(tester), '/${commandNames.first}');

      final int moveCount = random.nextInt(_largestMoveCount);
      for (int move = 0; move < moveCount; move += 1) {
        final bool movesDown = random.nextBool();
        position += movesDown ? 1 : -1;
        await tester.sendKeyEvent(
          movesDown
              ? LogicalKeyboardKey.arrowDown
              : LogicalKeyboardKey.arrowUp,
        );
        await tester.pump();
      }
      final String expected =
          '/${commandNames[position % commandNames.length]}';
      expect(_readSelectedCommand(tester), expected);

      await pressEnter(tester);
      expect(readComposerText(tester), '$expected ');
      expect(find.byType(SuggestionList), findsNothing);
      expect(sends.sentMessages, isEmpty);
    }
  });

  testWidgets('test_chat_composer_property_a_tapped_command_is_written', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88403);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final (:String command, :ScriptedMessageSends sends) =
          await _pumpRandomCommands(tester, random);
      await tester.enterText(findComposerField(), '/');
      await tester.pump();

      await tester.ensureVisible(find.text(command));
      await tester.pump();
      await tester.tap(find.text(command));
      await tester.pump();

      expect(readComposerText(tester), '$command ');
      expect(readComposerInput(tester).focusNode.hasFocus, isTrue);
      expect(sends.sentMessages, isEmpty);
    }
  });

  testWidgets('test_chat_composer_property_a_whole_command_is_sent', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88404);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final (:String command, :ScriptedMessageSends sends) =
          await _pumpRandomCommands(tester, random);
      await tester.enterText(findComposerField(), command);
      await tester.pump();
      expect(_readSelectedCommand(tester), command);

      await pressEnter(tester);
      expect(sends.sentMessages, <String>[command]);
      sends.pending.single.complete(null);
      await tester.pump();
      expect(readComposerText(tester), isEmpty);
    }
  });
}
