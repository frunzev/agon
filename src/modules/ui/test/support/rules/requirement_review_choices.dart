import 'package:agent_orchestration/shared/data/models/requirement_review.dart';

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
