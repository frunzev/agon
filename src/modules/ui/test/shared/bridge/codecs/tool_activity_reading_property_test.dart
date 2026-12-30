import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_chat_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/tool_activity_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/random_run_json.dart';
import '../support/random_tool_activities.dart';
import '../support/wire_json_edits.dart';

JsonObject _randomLineJsonWithBothDetails(Random random) {
  return <String, Object?>{
    ...randomLogLineJson(random),
    toolCallField: randomToolCallJson(random),
    toolOutputField: randomToolOutputJson(random),
  };
}

void main() {
  test('test_read_tool_activity_property_absent_or_null_reads_nothing', () {
    final Random random = seededRandom(73012);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = <String, Object?>{
        if (random.nextBool()) toolCallField: null,
        if (random.nextBool()) toolOutputField: null,
      };

      expect(readToolActivity(addUnknownWireFields(random, json)), isNull);
    }
  });

  test('test_read_tool_activity_property_both_details_raise_format', () {
    final Random random = seededRandom(73013);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = _randomLineJsonWithBothDetails(random);

      expect(() => readToolActivity(json), throwsFormatException);
      expect(() => decodeLogLine(json), throwsFormatException);
    }
  });

  test('test_read_tool_activity_property_reads_the_one_given_detail', () {
    final Random random = seededRandom(73014);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject callJson = randomToolCallJson(random);
      final JsonObject outputJson = randomToolOutputJson(random);

      final ToolActivity? call = readToolActivity(<String, Object?>{
        toolCallField: callJson,
      });
      final ToolActivity? output = readToolActivity(<String, Object?>{
        toolOutputField: outputJson,
        toolCallField: null,
      });

      expect(call, isA<ToolCall>());
      expect(writeToolActivity(call)[toolCallField], callJson);
      expect(output, isA<ToolOutput>());
      expect(writeToolActivity(output)[toolOutputField], outputJson);
    }
  });

  test('test_write_tool_activity_property_names_exactly_one_detail', () {
    final Random random = seededRandom(73015);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToolActivity? activity = pickOne(random, <ToolActivity?>[
        null,
        randomToolCall(random),
        randomToolOutput(random),
      ]);

      final JsonObject written = writeToolActivity(activity);

      expect(written.keys.toSet(), <String>{toolCallField, toolOutputField});
      final int givenDetailCount = written.values
          .where((Object? detail) => detail != null)
          .length;
      expect(givenDetailCount, activity == null ? 0 : 1);
      expect(
        writeToolActivity(readToolActivity(written)),
        writeToolActivity(activity),
      );
    }
  });

  test('test_write_tool_activity_property_round_trips_through_wire', () {
    final Random random = seededRandom(73016);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToolActivity activity = random.nextBool()
          ? randomToolCall(random)
          : randomToolOutput(random);

      final Object? reread = rereadThroughWire(writeToolActivity(activity));

      final ToolActivity? decoded = readToolActivity(decodeObject(reread));
      expect(decoded.runtimeType, activity.runtimeType);
      expect(writeToolActivity(decoded), writeToolActivity(activity));
    }
  });

  test('test_log_line_from_json_property_wrong_detail_kind_raises', () {
    final Random random = seededRandom(73017);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String detailField = pickOne(random, <String>[
        toolCallField,
        toolOutputField,
      ]);
      final Object wrongDetail = pickOne(random, <Object>[
        randomText(random),
        random.nextInt(100),
        <Object?>[randomToolCallJson(random)],
        random.nextBool(),
      ]);
      final JsonObject json = replaceWireField(
        randomLogLineJson(random),
        detailField,
        wrongDetail,
      );

      expect(() => decodeLogLine(json), throwsFormatException);
    }
  });
}
