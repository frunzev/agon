import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/codecs/tool_activity_values.dart';

import '../../support/random_inputs.dart';
import '../support/random_run_json.dart';
import '../support/wire_contract_checks.dart';
import '../support/wire_json_edits.dart';

const WireFields _fileChangeFields = WireFields(
  requiredFields: <String>['path', 'old_text', 'new_text'],
  optionalFields: <String>[],
  defaultedListFields: <String>[],
);

const WireFields _toolCallFields = WireFields(
  requiredFields: <String>['call_id', 'tool', 'input', 'file_changes'],
  optionalFields: <String>[],
  defaultedListFields: <String>[],
);

const WireFields _toolOutputFields = WireFields(
  requiredFields: <String>['call_id', 'text'],
  optionalFields: <String>[],
  defaultedListFields: <String>[],
);

const int _largestFileChangeCount = 4;

FileChange _randomFileChange(Random random) {
  return FileChange(
    path: randomText(random),
    oldText: randomText(random),
    newText: randomText(random),
  );
}

ToolCall _randomToolCall(Random random) {
  final int fileChangeCount = random.nextInt(_largestFileChangeCount);
  return ToolCall(
    callId: randomText(random),
    toolName: randomText(random),
    input: randomText(random),
    fileChanges: <FileChange>[
      for (int i = 0; i < fileChangeCount; i += 1) _randomFileChange(random),
    ],
  );
}

ToolOutput _randomToolOutput(Random random) {
  return ToolOutput(callId: randomText(random), text: randomText(random));
}

void main() {
  test('test_file_change_from_json_property_missing_fields_raise', () {
    final Random random = seededRandom(73001);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectRequiredFieldsAreNeeded(
        randomFileChangeJson(random),
        _fileChangeFields,
        FileChange.fromJson,
      );
    }
  });

  test('test_file_change_from_json_property_wrong_kinds_raise_format', () {
    final Random random = seededRandom(73002);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectWrongKindValuesAreRejected(
        random,
        randomFileChangeJson(random),
        FileChange.fromJson,
      );
    }
  });

  test('test_file_change_to_json_property_round_trips_through_text', () {
    final Random random = seededRandom(73003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FileChange change = _randomFileChange(random);

      expectPlainJsonThatDecodesBack(change, FileChange.fromJson);
      expect(change.toJson().keys.toSet(), _fileChangeFields.everyField);
    }
  });

  test('test_file_change_from_json_property_reads_each_field_by_name', () {
    final Random random = seededRandom(73004);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomFileChangeJson(random);

      final FileChange change = FileChange.fromJson(
        addUnknownWireFields(random, json),
      );

      expect(change.path, json['path']);
      expect(change.oldText, json['old_text']);
      expect(change.newText, json['new_text']);
    }
  });

  test('test_tool_call_from_json_property_missing_fields_raise', () {
    final Random random = seededRandom(73005);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectRequiredFieldsAreNeeded(
        randomToolCallJson(random),
        _toolCallFields,
        ToolCall.fromJson,
      );
    }
  });

  test('test_tool_call_from_json_property_wrong_kinds_raise_format', () {
    final Random random = seededRandom(73006);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectWrongKindValuesAreRejected(
        random,
        randomToolCallJson(random),
        ToolCall.fromJson,
      );
    }
  });

  test('test_tool_call_to_json_property_round_trips_through_text', () {
    final Random random = seededRandom(73007);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToolCall call = _randomToolCall(random);

      expectPlainJsonThatDecodesBack(call, ToolCall.fromJson);
      expect(call.toJson().keys.toSet(), _toolCallFields.everyField);
    }
  });

  test('test_tool_call_from_json_property_keeps_file_changes_in_order', () {
    final Random random = seededRandom(73008);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomToolCallJson(random);

      final ToolCall call = ToolCall.fromJson(json);

      final List<Object?> changes = json['file_changes']! as List<Object?>;
      expect(call.callId, json['call_id']);
      expect(call.toolName, json['tool']);
      expect(call.input, json['input']);
      expect(call.fileChanges.length, changes.length);
      for (int index = 0; index < changes.length; index += 1) {
        expect(call.fileChanges[index].toJson(), changes[index]);
      }
      expect(
        () => call.fileChanges.add(_randomFileChange(random)),
        throwsUnsupportedError,
      );
    }
  });

  test('test_tool_output_from_json_property_missing_fields_raise', () {
    final Random random = seededRandom(73009);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectRequiredFieldsAreNeeded(
        randomToolOutputJson(random),
        _toolOutputFields,
        ToolOutput.fromJson,
      );
    }
  });

  test('test_tool_output_from_json_property_wrong_kinds_raise_format', () {
    final Random random = seededRandom(73010);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectWrongKindValuesAreRejected(
        random,
        randomToolOutputJson(random),
        ToolOutput.fromJson,
      );
    }
  });

  test('test_tool_output_to_json_property_round_trips_through_text', () {
    final Random random = seededRandom(73011);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToolOutput output = _randomToolOutput(random);

      expectPlainJsonThatDecodesBack(output, ToolOutput.fromJson);
      expect(output.toJson(), <String, Object?>{
        'call_id': output.callId,
        'text': output.text,
      });
    }
  });
}
