import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';

enum RequirementImportance { high, medium, low }

final class RequirementApproval {
  const RequirementApproval({
    required this.approvedBy,
    required this.approvedAt,
  });

  final DeviceId approvedBy;
  final DateTime approvedAt;
}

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
    required this.approval,
  });

  final RequirementKey key;
  final RequirementImportance? importance;
  final RequirementApproval? approval;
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
      approved: review?.approval != null,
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
  required DeviceId approver,
  required DateTime now,
}) {
  RequirementApproval? earlierApproval;
  final List<RequirementReview> otherReviews = <RequirementReview>[];
  for (final RequirementReview review in reviews) {
    if (review.key == choice.key) {
      earlierApproval = review.approval;
    } else {
      otherReviews.add(review);
    }
  }

  RequirementApproval? approval;
  if (choice.approved) {
    approval =
        earlierApproval ??
        RequirementApproval(approvedBy: approver, approvedAt: now);
  }
  final bool isEmpty = choice.importance == null && approval == null;
  if (!isEmpty) {
    otherReviews.add(
      RequirementReview(
        key: choice.key,
        importance: choice.importance,
        approval: approval,
      ),
    );
  }
  return List<RequirementReview>.unmodifiable(otherReviews);
}
