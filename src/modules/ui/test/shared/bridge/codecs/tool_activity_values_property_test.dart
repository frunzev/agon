import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/tool_activity_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/random_run_json.dart';
import '../support/random_tool_activities.dart';
import '../support/wire_contract_checks.dart';
import '../support/wire_encoded_model.dart';
import '../support/wire_encoded_runs.dart';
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
  defaultedListFields: <String>['file_diffs'],
);

void main() {
  test('test_file_change_from_json_property_missing_fields_raise', () {
    final Random random = seededRandom(73001);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectRequiredFieldsAreNeeded(
        randomFileChangeJson(random),
        _fileChangeFields,
        decodeWireEncodedFileChange,
      );
    }
  });

  test('test_file_change_from_json_property_wrong_kinds_raise_format', () {
    final Random random = seededRandom(73002);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectWrongKindValuesAreRejected(
        random,
        randomFileChangeJson(random),
        decodeWireEncodedFileChange,
      );
    }
  });

  test('test_file_change_to_json_property_round_trips_through_text', () {
    final Random random = seededRandom(73003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FileChange change = randomFileChange(random);

      expectPlainJsonThatDecodesBack(
        WireEncodedModel<FileChange>(
          model: change,
          encodeModel: encodeFileChange,
        ),
        decodeWireEncodedFileChange,
      );
      expect(
        encodeFileChange(change).keys.toSet(),
        _fileChangeFields.everyField,
      );
    }
  });

  test('test_file_change_from_json_property_reads_each_field_by_name', () {
    final Random random = seededRandom(73004);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomFileChangeJson(random);

      final FileChange change = decodeFileChange(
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
        decodeWireEncodedToolCall,
      );
    }
  });

  test('test_tool_call_from_json_property_wrong_kinds_raise_format', () {
    final Random random = seededRandom(73006);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectWrongKindValuesAreRejected(
        random,
        randomToolCallJson(random),
        decodeWireEncodedToolCall,
      );
    }
  });

  test('test_tool_call_to_json_property_round_trips_through_text', () {
    final Random random = seededRandom(73007);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToolCall call = randomToolCall(random);

      expectPlainJsonThatDecodesBack(
        WireEncodedModel<ToolCall>(model: call, encodeModel: encodeToolCall),
        decodeWireEncodedToolCall,
      );
      expect(encodeToolCall(call).keys.toSet(), _toolCallFields.everyField);
    }
  });

  test('test_tool_call_from_json_property_keeps_file_changes_in_order', () {
    final Random random = seededRandom(73008);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomToolCallJson(random);

      final ToolCall call = decodeToolCall(json);

      final List<Object?> changes = json['file_changes']! as List<Object?>;
      expect(call.callId, json['call_id']);
      expect(call.toolName, json['tool']);
      expect(call.input, json['input']);
      expect(call.fileChanges.length, changes.length);
      for (int index = 0; index < changes.length; index += 1) {
        expect(encodeFileChange(call.fileChanges[index]), changes[index]);
      }
      expect(
        () => call.fileChanges.add(randomFileChange(random)),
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
        decodeWireEncodedToolOutput,
      );
    }
  });

  test('test_tool_output_from_json_property_wrong_kinds_raise_format', () {
    final Random random = seededRandom(73010);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectWrongKindValuesAreRejected(
        random,
        randomToolOutputJson(random),
        decodeWireEncodedToolOutput,
      );
    }
  });

  test('test_tool_output_to_json_property_round_trips_through_text', () {
    final Random random = seededRandom(73011);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToolOutput output = randomToolOutput(random);

      expectPlainJsonThatDecodesBack(
        WireEncodedModel<ToolOutput>(
          model: output,
          encodeModel: encodeToolOutput,
        ),
        decodeWireEncodedToolOutput,
      );
      expect(encodeToolOutput(output), <String, Object?>{
        'call_id': output.callId,
        'text': output.text,
        'file_diffs': <JsonObject>[
          for (final FileDiff diff in output.fileDiffs) encodeFileDiff(diff),
        ],
      });
    }
  });
}
