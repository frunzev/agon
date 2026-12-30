import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_round_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../data/models/support/random_run_records.dart';
import '../support/random_branching_json.dart';
import '../support/wire_contract_checks.dart';
import '../support/wire_encoded_model.dart';
import '../support/wire_encoded_runs.dart';
import '../support/wire_json_edits.dart';

const WireFields _earlierRoundFields = WireFields(
  requiredFields: <String>['status'],
  optionalFields: <String>['started_at', 'finished_at', 'result', 'outcome'],
  defaultedListFields: <String>[],
);

const WireFields _runNoteFields = WireFields(
  requiredFields: <String>['at', 'text'],
  optionalFields: <String>[],
  defaultedListFields: <String>[],
);

RunNote _randomLocalRunNote(Random random) {
  return RunNote(at: randomLocalMoment(random), text: randomText(random));
}

void main() {
  test('test_earlier_round_from_json_property_missing_fields_follow_node', () {
    final Random random = seededRandom(52901);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomEarlierRoundJson(random);

      expectRequiredFieldsAreNeeded(
        json,
        _earlierRoundFields,
        decodeWireEncodedEarlierRound,
      );
      expectOptionalFieldsMayBeLeftOut(
        random,
        json,
        _earlierRoundFields,
        decodeWireEncodedEarlierRound,
      );
    }
  });

  test('test_earlier_round_from_json_property_wrong_kinds_raise_format', () {
    final Random random = seededRandom(52902);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectWrongKindValuesAreRejected(
        random,
        randomEarlierRoundJson(random),
        decodeWireEncodedEarlierRound,
      );
    }
  });

  test('test_earlier_round_from_json_property_reads_each_field_by_name', () {
    final Random random = seededRandom(52903);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomEarlierRoundJson(random);

      final EarlierRound round = decodeEarlierRound(
        addUnknownWireFields(random, json),
      );

      expect(round.status.wireName, json['status']);
      expectSameMoment(round.startedAt, json['started_at']);
      expectSameMoment(round.finishedAt, json['finished_at']);
      expect(round.result, json['result']);
      expect(round.outcome, json['outcome']);
    }
  });

  test('test_earlier_round_to_json_property_writes_exactly_node_fields', () {
    final Random random = seededRandom(52904);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject encoded = encodeEarlierRound(
        randomEarlierRound(random),
      );

      expect(encoded.keys.toSet(), equals(_earlierRoundFields.everyField));
    }
  });

  test('test_earlier_round_to_json_property_values_mirror_round_in_utc', () {
    final Random random = seededRandom(52905);

    for (int i = 0; i < propertyIterations; i += 1) {
      final EarlierRound round = randomEarlierRound(random);

      final JsonObject encoded = encodeEarlierRound(round);

      expect(encoded['status'], round.status.wireName);
      expectOptionalUtcMomentText(encoded['started_at'], round.startedAt);
      expectOptionalUtcMomentText(encoded['finished_at'], round.finishedAt);
      expect(encoded['result'], round.result);
      expect(encoded['outcome'], round.outcome);
    }
  });

  test('test_earlier_round_to_json_property_plain_json_decodes_back', () {
    final Random random = seededRandom(52906);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectPlainJsonThatDecodesBack(
        WireEncodedModel<EarlierRound>(
          model: randomEarlierRound(random),
          encodeModel: encodeEarlierRound,
        ),
        decodeWireEncodedEarlierRound,
      );
    }
  });

  test('test_run_note_from_json_property_missing_fields_follow_node', () {
    final Random random = seededRandom(52913);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectRequiredFieldsAreNeeded(
        randomRunNoteJson(random),
        _runNoteFields,
        decodeWireEncodedRunNote,
      );
    }
  });

  test('test_run_note_from_json_property_wrong_kinds_raise_format', () {
    final Random random = seededRandom(52914);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectWrongKindValuesAreRejected(
        random,
        randomRunNoteJson(random),
        decodeWireEncodedRunNote,
      );
    }
  });

  test('test_run_note_from_json_property_reads_each_field_by_name', () {
    final Random random = seededRandom(52915);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject json = randomRunNoteJson(random);

      final RunNote note = decodeRunNote(addUnknownWireFields(random, json));

      expectSameMoment(note.at, json['at']);
      expect(note.text, json['text']);
    }
  });

  test('test_run_note_to_json_property_writes_exactly_node_fields', () {
    final Random random = seededRandom(52916);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject encoded = encodeRunNote(_randomLocalRunNote(random));

      expect(encoded.keys.toSet(), equals(_runNoteFields.everyField));
    }
  });

  test('test_run_note_to_json_property_values_mirror_the_note_in_utc', () {
    final Random random = seededRandom(52917);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RunNote note = _randomLocalRunNote(random);

      final JsonObject encoded = encodeRunNote(note);

      expectUtcMomentText(encoded['at'], note.at);
      expect(encoded['text'], note.text);
    }
  });

  test('test_run_note_to_json_property_plain_json_decodes_back', () {
    final Random random = seededRandom(52918);

    for (int i = 0; i < propertyIterations; i += 1) {
      expectPlainJsonThatDecodesBack(
        WireEncodedModel<RunNote>(
          model: _randomLocalRunNote(random),
          encodeModel: encodeRunNote,
        ),
        decodeWireEncodedRunNote,
      );
    }
  });
}
