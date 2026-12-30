import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/requirement_review_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/hostile_texts.dart';
import '../support/random_moments.dart';
import '../support/wire_contract_checks.dart';
import '../support/wire_json_edits.dart';

const WireFields _approvalFields = WireFields(
  requiredFields: <String>['approved_by', 'approved_at'],
  optionalFields: <String>[],
  defaultedListFields: <String>[],
);
const WireFields _reviewFields = WireFields(
  requiredFields: <String>['repository_address', 'feature', 'scenario'],
  optionalFields: <String>['importance', 'approval'],
  defaultedListFields: <String>[],
);
const WireFields _choiceFields = WireFields(
  requiredFields: <String>[
    'repository_address',
    'feature',
    'scenario',
    'approved',
  ],
  optionalFields: <String>['importance'],
  defaultedListFields: <String>[],
);

RequirementImportanceValue? _randomImportance(Random random) {
  return pickOne(random, <RequirementImportanceValue?>[
    null,
    ...RequirementImportanceValue.values,
  ]);
}

RequirementApprovalValue _randomApproval(Random random) {
  return RequirementApprovalValue(
    approvedBy: randomHostileText(random),
    approvedAt: randomPreciseMoment(random),
  );
}

RequirementReviewValue _randomReview(Random random) {
  return RequirementReviewValue(
    repositoryAddress: randomHostileText(random),
    feature: randomHostileText(random),
    scenario: randomHostileText(random),
    importance: _randomImportance(random),
    approval: random.nextBool() ? _randomApproval(random) : null,
  );
}

RequirementReviewChoiceValue _randomChoice(Random random) {
  return RequirementReviewChoiceValue(
    repositoryAddress: randomHostileText(random),
    feature: randomHostileText(random),
    scenario: randomHostileText(random),
    importance: _randomImportance(random),
    approved: random.nextBool(),
  );
}

void _expectWireContract(
  Random random, {
  required JsonEncodable value,
  required WireFields fields,
  required JsonEncodable Function(Object? json) decode,
}) {
  final JsonObject json = decodeObject(reencodeAsJsonText(value));

  expectPlainJsonThatDecodesBack(value, decode);
  expectRequiredFieldsAreNeeded(json, fields, decode);
  expectOptionalFieldsMayBeLeftOut(random, json, fields, decode);
  expectWrongKindValuesAreRejected(random, json, decode);
  expect(
    reencodeAsJsonText(decode(addUnknownWireFields(random, json))),
    equals(json),
  );
}

void main() {
  test('test_requirement_approval_value_property_follows_the_wire', () {
    final Random random = seededRandom(730101);

    for (int i = 0; i < propertyIterations; i += 1) {
      _expectWireContract(
        random,
        value: _randomApproval(random),
        fields: _approvalFields,
        decode: RequirementApprovalValue.fromJson,
      );
    }
  });

  test('test_requirement_approval_value_property_keeps_the_moment', () {
    final Random random = seededRandom(730102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementApprovalValue approval = _randomApproval(random);

      final RequirementApprovalValue reread =
          RequirementApprovalValue.fromJson(reencodeAsJsonText(approval));

      expect(reread.approvedBy, approval.approvedBy);
      expect(reread.approvedAt.isAtSameMomentAs(approval.approvedAt), isTrue);
    }
  });

  test('test_requirement_review_value_property_follows_the_wire', () {
    final Random random = seededRandom(730103);

    for (int i = 0; i < propertyIterations; i += 1) {
      _expectWireContract(
        random,
        value: _randomReview(random),
        fields: _reviewFields,
        decode: RequirementReviewValue.fromJson,
      );
    }
  });

  test('test_requirement_review_value_property_round_trips_each_field', () {
    final Random random = seededRandom(730104);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementReviewValue review = _randomReview(random);

      final RequirementReviewValue reread = RequirementReviewValue.fromJson(
        reencodeAsJsonText(review),
      );

      expect(reread.repositoryAddress, review.repositoryAddress);
      expect(reread.feature, review.feature);
      expect(reread.scenario, review.scenario);
      expect(reread.importance, review.importance);
      expect(reread.approval == null, review.approval == null);
    }
  });

  test('test_requirement_review_choice_value_property_follows_the_wire', () {
    final Random random = seededRandom(730105);

    for (int i = 0; i < propertyIterations; i += 1) {
      _expectWireContract(
        random,
        value: _randomChoice(random),
        fields: _choiceFields,
        decode: RequirementReviewChoiceValue.fromJson,
      );
    }
  });

  test('test_requirement_review_choice_value_property_round_trips', () {
    final Random random = seededRandom(730106);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementReviewChoiceValue choice = _randomChoice(random);

      final RequirementReviewChoiceValue reread =
          RequirementReviewChoiceValue.fromJson(reencodeAsJsonText(choice));

      expect(reread.repositoryAddress, choice.repositoryAddress);
      expect(reread.feature, choice.feature);
      expect(reread.scenario, choice.scenario);
      expect(reread.importance, choice.importance);
      expect(reread.approved, choice.approved);
    }
  });

  test('test_requirement_importance_value_decode_property_inverts_names', () {
    final Random random = seededRandom(730107);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementImportanceValue importance = pickOne(
        random,
        RequirementImportanceValue.values,
      );
      final String unknownName =
          '${importance.wireName}${randomText(random)}x';

      expect(
        RequirementImportanceValue.decode(importance.wireName),
        importance,
      );
      expect(
        () => RequirementImportanceValue.decode(unknownName),
        throwsFormatException,
      );
    }
  });
}
