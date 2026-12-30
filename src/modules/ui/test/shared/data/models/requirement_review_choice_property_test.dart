import 'dart:math';

import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../features/projects/review_requirements/support/random_requirements.dart';
import '../../../features/projects/review_requirements/support/random_review_choices.dart';
import '../../../support/random_inputs.dart';

List<String> _listKeyParts(RequirementKey key) {
  return <String>[key.repositoryAddress, key.feature, key.scenario];
}

void main() {
  test('test_requirement_key_property_equality_follows_every_part', () {
    final Random random = seededRandom(730401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementKey first = randomRequirementKey(random);
      final RequirementKey second = randomRequirementKey(random);
      final bool hasSameParts =
          _listKeyParts(first).join('|') == _listKeyParts(second).join('|');

      expect(first == second, hasSameParts);
      expect(second == first, hasSameParts);
      expect(<RequirementKey>{first, second}.length, hasSameParts ? 1 : 2);
      expect(<Object>{first}.contains(first.scenario), isFalse);
      if (hasSameParts) {
        expect(first.hashCode, second.hashCode);
      }
    }
  });

  test('test_requirement_review_choice_from_property_keeps_the_review', () {
    final Random random = seededRandom(730402);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementKey key = randomRequirementKey(random);
      final RequirementReview? review = randomReview(random, key);

      final RequirementReviewChoice choice = RequirementReviewChoice.from(
        review,
        key: key,
      );

      expect(choice.key, key);
      expect(choice.importance, review?.importance);
      expect(choice.approved, review != null && review.isApproved);
    }
  });

  test('test_with_importance_property_changes_only_the_importance', () {
    final Random random = seededRandom(730403);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementReviewChoice choice = randomReviewChoice(random);
      final RequirementImportance importance = pickOne(
        random,
        RequirementImportance.values,
      );

      final RequirementReviewChoice changed = choice.withImportance(
        importance,
      );

      expect(changed.key, choice.key);
      expect(changed.importance, importance);
      expect(changed.approved, choice.approved);
    }
  });

  test('test_with_approval_property_twice_flipped_is_the_same', () {
    final Random random = seededRandom(730404);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementReviewChoice choice = randomReviewChoice(random);

      final RequirementReviewChoice flipped = choice.withApproval(
        approved: !choice.approved,
      );
      final RequirementReviewChoice restored = flipped.withApproval(
        approved: !flipped.approved,
      );

      expect(flipped.approved, isNot(choice.approved));
      expect(flipped.key, choice.key);
      expect(flipped.importance, choice.importance);
      expect(restored.approved, choice.approved);
    }
  });
}
