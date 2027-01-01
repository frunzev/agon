import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_reply.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';

const int _mostActions = 4;
const int _mostTextParts = 5;
const List<String> _fencedParts = <String>[
  '```',
  '\n```\n',
  '```sh\nmake\n```',
  '```agon\n[]\n```',
  '```answers\nYes\n```',
  '"quoted"',
  r'\',
];

String _randomActionText(Random random) {
  return <String>[
    for (int part = random.nextInt(_mostTextParts); part > 0; part -= 1)
      if (random.nextBool())
        randomText(random)
      else
        pickOne(random, _fencedParts),
  ].join();
}

List<JsonObject> _keep(List<JsonObject> actions) => actions;

List<JsonObject> _randomActions(Random random) {
  return <JsonObject>[
    for (int i = 0; i < random.nextInt(_mostActions + 1); i += 1)
      <String, Object?>{
        'command': 'command_$i',
        'text': _randomActionText(random),
        'number': random.nextInt(100),
      },
  ];
}

void main() {
  test('test_read_agon_actions_property_reads_back_every_action', () {
    final Random random = seededRandom(90111);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<JsonObject> written = _randomActions(random);
      final List<AgonAction> read = readAgonActions(
        writeAgonReply(randomWordPhrase(random), written),
      );

      final List<JsonObject> readBack = <JsonObject>[
        for (final AgonAction action in read)
          <String, Object?>{'command': action.name, ...action.arguments},
      ];
      expect(readBack, written);
    }
  });

  test('test_read_agon_speech_property_leaves_out_the_actions', () {
    final Random random = seededRandom(90112);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String speech = randomWordPhrase(random).trim();

      expect(
        readAgonSpeech(writeAgonReply(speech, _randomActions(random))),
        speech,
      );
      expect(readAgonActions(speech), isEmpty);
    }
  });

  test('test_read_agon_actions_property_reads_every_block_of_a_reply', () {
    final Random random = seededRandom(90114);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<List<JsonObject>> blocks = <List<JsonObject>>[
        for (int block = 0; block < 1 + random.nextInt(3); block += 1)
          _randomActions(random),
      ];
      final String speech = randomWordPhrase(random).trim();
      final String reply = <String>[
        for (final List<JsonObject> block in blocks)
          '```agon\n${jsonEncode(block)}\n```',
        speech,
      ].join();

      expect(
        readAgonActions(reply),
        hasLength(blocks.expand<JsonObject>(_keep).length),
      );
      expect(readAgonSpeech(reply), speech);
    }
  });

  test('test_read_agon_actions_property_refuses_a_block_without_a_list', () {
    final Random random = seededRandom(90113);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String block = jsonEncode(<String, Object?>{
        'command': randomText(random),
      });

      expect(
        () => readAgonActions('```agon\n$block\n```'),
        throwsFormatException,
      );
    }
  });
}
