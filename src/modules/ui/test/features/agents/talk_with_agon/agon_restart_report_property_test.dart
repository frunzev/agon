import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command_list.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_interruption.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_restart_report.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/agon_progress.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';

const int _mostQuestions = 6;
const int _mostCommands = 6;
const Duration _answeringTime = Duration(minutes: 1);
const DeviceId _thisDevice = DeviceId('this-device');
const DeviceId _otherDevice = DeviceId('another-device');

typedef _AskedQuestion = ({ChatMessage message, bool isOwn, bool hasCommands});

bool _awaitsResults(_AskedQuestion asked, AgonTurn turn) {
  return turn == AgonTurn.working ||
      turn == AgonTurn.answered && asked.hasCommands;
}

ChatMessage _write(ChatAuthor author, String text, DateTime at) {
  return ChatMessage(
    at: at,
    author: author,
    text: text,
    isError: false,
    waitingToSend: false,
  );
}

List<String> _nameCommands(int commandCount) {
  return <String>[
    for (int command = 0; command < commandCount; command += 1)
      'command_$command',
  ];
}

String _writeAnswer(List<String> commandNames) {
  return writeAgonReply('On it.', <JsonObject>[
    for (final String name in commandNames) <String, Object?>{'command': name},
  ]);
}

final class _RandomTalk {
  _RandomTalk(this.random) : _now = randomUtcMoment(random);

  final Random random;
  final List<_AskedQuestion> asked = <_AskedQuestion>[];
  final List<ChatMessage> messages = <ChatMessage>[];
  final Set<DateTime> toldMoments = <DateTime>{};
  DateTime _now;

  void askAndAnswer() {
    final bool isOwn = random.nextBool();
    final String question = writeAgonNote(
      _pickNote(),
      writtenOn: isOwn ? _thisDevice : _otherDevice,
    );
    final int commandCount = random.nextInt(_mostCommands);
    final String answer = _writeAnswer(_nameCommands(commandCount));

    asked.add((
      message: _say(ChatAuthor.you, question),
      isOwn: isOwn,
      hasCommands: commandCount > 0,
    ));
    _say(ChatAuthor.agent, answer);
  }

  AgonNote _pickNote() {
    if (asked.isEmpty || random.nextBool()) {
      return TaskAnswerNote(
        taskTitle: randomText(random),
        answer: randomText(random),
      );
    }

    final DateTime toldMoment = pickOne(random, asked).message.at;
    toldMoments.add(toldMoment);
    return AgonResultsNote(const <AgonResult>[], askedAt: toldMoment);
  }

  ChatMessage _say(ChatAuthor author, String text) {
    _now = _now.add(_answeringTime);
    final ChatMessage message = _write(author, text, _now);
    messages.add(message);
    return message;
  }
}

AgonExchange _answerWithCommands(
  List<String> commandNames, {
  required DateTime askedAt,
}) {
  return (
    question: _write(ChatAuthor.you, 'make them', askedAt),
    answers: <String>[
      for (final String name in commandNames) _writeAnswer(<String>[name]),
    ],
    turn: AgonTurn.answered,
  );
}

List<String> _listItemWritingCommands() {
  return <String>[
    for (final MapEntry<String, AgonCommand> entry in agonCommands.entries)
      if (entry.value is WriteItemCommand) entry.key,
  ];
}

List<String?> _readProblems(List<AgonResult> results) {
  return <String?>[for (final AgonResult result in results) result.problem];
}

void main() {
  final AppDependencies dependencies = buildGalleryDependencies();

  test('test_list_cut_off_questions_property_own_ones_nobody_told', () {
    final Random random = seededRandom(2747203);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _RandomTalk talk = _RandomTalk(random);
      for (
        int question = random.nextInt(_mostQuestions);
        question >= 0;
        question -= 1
      ) {
        talk.askAndAnswer();
      }
      final AgonTurn turn = pickOne(random, AgonTurn.values);
      final int latestBegun = random.nextInt(talk.asked.length + 1) - 1;
      final AgonProgress? progress = latestBegun < 0
          ? null
          : AgonProgress(
              askedAt: talk.asked[latestBegun].message.at.toLocal(),
              doneItemIds: const <String?>[],
            );

      final List<ChatMessage> cutOffQuestions = listCutOffQuestions(
        chat: AgonChat(messages: talk.messages, turn: turn),
        progress: progress,
        writtenOn: _thisDevice,
      );

      final int lastPosition = talk.asked.length - 1;
      expect(cutOffQuestions, <ChatMessage>[
        for (final (int position, _AskedQuestion asked) in talk.asked.indexed)
          if (asked.isOwn &&
              position >= latestBegun &&
              !talk.toldMoments.contains(asked.message.at) &&
              _awaitsResults(
                asked,
                position == lastPosition ? turn : AgonTurn.answered,
              ))
            asked.message,
      ]);
    }
  });

  test('test_report_cut_off_answer_property_each_command_is_told_once', () {
    final Random random = seededRandom(2747201);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DateTime askedAt = randomUtcMoment(random);
      final int commandCount = random.nextInt(_mostCommands);
      final int doneCount = random.nextInt(commandCount + 1);
      final int unknownCount = min(1, commandCount - doneCount);
      final List<String> commandNames = _nameCommands(commandCount);

      final List<AgonResult> results = reportCutOffAnswer(
        exchange: _answerWithCommands(commandNames, askedAt: askedAt),
        progress: AgonProgress(
          askedAt: askedAt.toLocal(),
          doneItemIds: List<String?>.filled(doneCount, null),
        ),
        dependencies: dependencies,
      );

      expect(<String>[
        for (final AgonResult result in results) result.command,
      ], commandNames);
      expect(_readProblems(results), <String?>[
        ...List<String?>.filled(doneCount, null),
        ...List<String>.filled(
          unknownCount,
          AgonInterruption.closedDuring.problem,
        ),
        ...List<String>.filled(
          commandCount - doneCount - unknownCount,
          AgonInterruption.closedBefore.problem,
        ),
      ]);
    }
  });

  test('test_report_cut_off_answer_property_a_deleted_item_has_no_card', () {
    final Random random = seededRandom(2747204);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DateTime askedAt = randomUtcMoment(random);
      final String commandName = pickOne(random, _listItemWritingCommands());

      final List<AgonResult> results = reportCutOffAnswer(
        exchange: _answerWithCommands(<String>[commandName], askedAt: askedAt),
        progress: AgonProgress(
          askedAt: askedAt.toLocal(),
          doneItemIds: <String?>['deleted-since-$i'],
        ),
        dependencies: dependencies,
      );

      expect(results.single.command, commandName);
      expect(results.single.item, isNull);
      expect(results.single.problem, isNull);
    }
  });

  test('test_report_cut_off_answer_property_older_progress_says_nothing', () {
    final Random random = seededRandom(2747202);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DateTime askedAt = randomUtcMoment(random);
      final int commandCount = 1 + random.nextInt(_mostCommands);
      final Duration age = Duration(microseconds: 1 + random.nextInt(1000));
      final AgonProgress olderProgress = AgonProgress(
        askedAt: askedAt.subtract(age),
        doneItemIds: List<String?>.filled(commandCount, null),
      );

      final List<AgonResult> results = reportCutOffAnswer(
        exchange: _answerWithCommands(
          _nameCommands(commandCount),
          askedAt: askedAt,
        ),
        progress: random.nextBool() ? olderProgress : null,
        dependencies: dependencies,
      );

      expect(
        _readProblems(results),
        List<String>.filled(
          commandCount,
          AgonInterruption.closedBefore.problem,
        ),
      );
    }
  });
}
