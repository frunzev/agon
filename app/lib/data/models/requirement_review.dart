import 'package:flutter/foundation.dart';

enum RequirementImportance { high, medium, low }

@immutable
final class RequirementKey {
  const RequirementKey({
    required this.repositoryAddress,
    required this.feature,
    required this.scenario,
  });

  final String repositoryAddress;
  final String feature;
  final String scenario;

  @override
  bool operator ==(Object other) {
    return other is RequirementKey &&
        other.repositoryAddress == repositoryAddress &&
        other.feature == feature &&
        other.scenario == scenario;
  }

  @override
  int get hashCode => Object.hash(repositoryAddress, feature, scenario);
}

final class RequirementReview {
  const RequirementReview({
    required this.key,
    required this.importance,
    required this.isApproved,
  });

  final RequirementKey key;
  final RequirementImportance? importance;
  final bool isApproved;
}

final class RequirementReviewChoice {
  const RequirementReviewChoice({
    required this.key,
    required this.importance,
    required this.approved,
  });

  factory RequirementReviewChoice.from(
    RequirementReview? review, {
    required RequirementKey key,
  }) {
    return RequirementReviewChoice(
      key: key,
      importance: review?.importance,
      approved: review?.isApproved ?? false,
    );
  }

  final RequirementKey key;
  final RequirementImportance? importance;
  final bool approved;

  RequirementReviewChoice withImportance(RequirementImportance importance) {
    return RequirementReviewChoice(
      key: key,
      importance: importance,
      approved: approved,
    );
  }

  RequirementReviewChoice withApproval({required bool approved}) {
    return RequirementReviewChoice(
      key: key,
      importance: importance,
      approved: approved,
    );
  }
}

List<RequirementReview> applyRequirementReviewChoice({
  required List<RequirementReview> reviews,
  required RequirementReviewChoice choice,
}) {
  final List<RequirementReview> otherReviews = <RequirementReview>[];
  for (final RequirementReview review in reviews) {
    if (review.key != choice.key) {
      otherReviews.add(review);
    }
  }

  final bool isEmpty = choice.importance == null && !choice.approved;
  if (!isEmpty) {
    otherReviews.add(
      RequirementReview(
        key: choice.key,
        importance: choice.importance,
        isApproved: choice.approved,
      ),
    );
  }
  return List<RequirementReview>.unmodifiable(otherReviews);
}
