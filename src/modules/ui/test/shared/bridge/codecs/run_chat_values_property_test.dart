import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_chat_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/tool_activity_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/random_run_json.dart';
import '../support/wire_contract_checks.dart';
import '../support/wire_encoded_model.dart';
import '../support/wire_encoded_runs.dart';
import '../support/wire_json_edits.dart';
import '../support/wire_name_checks.dart';

const WireFields _logLineFields = WireFields(
  requiredFields: <String>['at', 'step_name', 'text', 'is_error'],
  optionalFields: <String>['tool_call', 'tool_output'],
  defaultedListFields: <String>[],
);

const WireFields _chatMessageFields = WireFields(
  requiredFields: <String>[
    'at',
    'author',
    'text',
    'is_error',
    'waiting_to_send',
  ],
  optionalFields: <String>['for_step', 'read_at'],
  defaultedListFields: <String>[],
);

ToolActivity? _randomToolActivity(Random random) {
  return pickOne(random, <ToolActivity?>[
    null,
    decodeToolCall(randomToolCallJson(random)),
    decodeToolOutput(randomToolOutputJson(random)),
  ]);
}

LogLine _randomLocalLogLine(Random random) {
  return LogLine(
    at: randomLocalMoment(random),
    stepName: randomText(random),
    text: randomText(random),
    isError: random.nextBool(),
    toolActivity: _randomToolActivity(random),
  );
}

ChatMessage _randomLocalChatMessage(Random random) {
  return ChatMessage(
    at: randomLocalMoment(random),
    author: pickOne(random, ChatAuthor.values),
    text: randomText(random),
    isError: random.nextBool(),
    waitingToSend: random.nextBool(),
  );
}

void main() {
  test('test_chat_author_decode_property_reads_every_wire_name', () {
    expectDecodesEveryWireName(ChatAuthor.values, ChatAuthor.decode);
  });

  test('test_chat_author_decode_property_rejects_near_misses', () {
    final Random random = seededRandom(52801);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectRejectsNearMissWireNames(
        random,
        ChatAuthor.values,
        ChatAuthor.decode,
      );
    }
  });

  test('test_chat_author_decode_property_rejects_non_text', () {
    final Random random = seededRandom(52802);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectRejectsWireNamesOfAnotherKind(
        random,
        ChatAuthor.values,
        ChatAuthor.decode,
      );
    }
  });

  test('test_log_line_from_json_property_missing_fields_follow_node', () {
    final Random random = seededRandom(52803);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectRequiredFieldsAreNeeded(
        randomLogLineJson(random),
        _logLineFields,
        decodeWireEncodedLogLine,
      );
    }
  });

  test('test_log_line_from_json_property_wrong_kinds_raise_format', () {
    final Random random = seededRandom(52804);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectWrongKindValuesAreRejected(
        random,
        randomLogLineJson(random),
        decodeWireEncodedLogLine,
      );
    }
  });

  test('test_log_line_from_json_property_reads_each_field_by_name', () {
    final Random random = seededRandom(52805);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomLogLineJson(random);

      final LogLine line = decodeLogLine(addUnknownWireFields(random, json));

      expectSameMoment(line.at, json['at']);
      expect(line.stepName, json['step_name']);
      expect(line.text, json['text']);
      expect(line.isError, json['is_error']);
      expect(writeToolActivity(line.toolActivity), <String, Object?>{
        'tool_call': json['tool_call'],
        'tool_output': json['tool_output'],
      });
    }
  });

  test('test_log_line_from_json_property_tool_details_may_be_left_out', () {
    final Random random = seededRandom(52815);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectOptionalFieldsMayBeLeftOut(
        random,
        randomLogLineJson(random),
        _logLineFields,
        decodeWireEncodedLogLine,
      );
    }
  });

  test('test_log_line_to_json_property_writes_exactly_node_fields', () {
    final Random random = seededRandom(52806);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject encoded = encodeLogLine(_randomLocalLogLine(random));

      expect(encoded.keys.toSet(), equals(_logLineFields.everyField));
    }
  });

  test('test_log_line_to_json_property_values_mirror_the_line_in_utc', () {
    final Random random = seededRandom(52807);

    for (int i = 0; i < propertyIterations; i += 1) {
      final LogLine line = _randomLocalLogLine(random);

      final JsonObject encoded = encodeLogLine(line);

      expectUtcMomentText(encoded['at'], line.at);
      expect(encoded['step_name'], line.stepName);
      expect(encoded['text'], line.text);
      expect(encoded['is_error'], line.isError);
      expect(
        encoded['tool_call'],
        writeToolActivity(line.toolActivity)['tool_call'],
      );
    }
  });

  test('test_log_line_to_json_property_plain_json_decodes_back', () {
    final Random random = seededRandom(52808);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectPlainJsonThatDecodesBack(
        WireEncodedModel<LogLine>(
          model: _randomLocalLogLine(random),
          encodeModel: encodeLogLine,
        ),
        decodeWireEncodedLogLine,
      );
    }
  });

  test('test_chat_message_from_json_property_missing_fields_follow_node', () {
    final Random random = seededRandom(52809);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectRequiredFieldsAreNeeded(
        removeWireField(randomChatMessageJson(random), 'choice'),
        _chatMessageFields,
        decodeWireEncodedChatMessage,
      );
    }
  });

  test('test_chat_message_from_json_property_wrong_kinds_raise_format', () {
    final Random random = seededRandom(52810);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectWrongKindValuesAreRejected(
        random,
        randomChatMessageJson(random),
        decodeWireEncodedChatMessage,
      );
    }
  });

  test('test_chat_message_from_json_property_reads_each_field_by_name', () {
    final Random random = seededRandom(52811);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomChatMessageJson(random);

      final ChatMessage message = decodeChatMessage(
        addUnknownWireFields(random, json),
      );

      expectSameMoment(message.at, json['at']);
      expect(message.author.wireName, json['author']);
      expect(message.text, json['text']);
      expect(message.isError, json['is_error']);
      expect(message.waitingToSend, json['waiting_to_send']);
    }
  });

  test('test_chat_message_to_json_property_writes_exactly_node_fields', () {
    final Random random = seededRandom(52812);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject encoded = encodeChatMessage(
        _randomLocalChatMessage(random),
      );

      expect(encoded.keys.toSet(), equals(_chatMessageFields.everyField));
    }
  });

  test('test_chat_message_to_json_property_values_mirror_message_in_utc', () {
    final Random random = seededRandom(52813);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ChatMessage message = _randomLocalChatMessage(random);

      final JsonObject encoded = encodeChatMessage(message);

      expectUtcMomentText(encoded['at'], message.at);
      expect(encoded['author'], message.author.wireName);
      expect(encoded['text'], message.text);
      expect(encoded['is_error'], message.isError);
      expect(encoded['waiting_to_send'], message.waitingToSend);
    }
  });

  test('test_chat_message_to_json_property_plain_json_decodes_back', () {
    final Random random = seededRandom(52814);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectPlainJsonThatDecodesBack(
        WireEncodedModel<ChatMessage>(
          model: _randomLocalChatMessage(random),
          encodeModel: encodeChatMessage,
        ),
        decodeWireEncodedChatMessage,
      );
    }
  });
}
