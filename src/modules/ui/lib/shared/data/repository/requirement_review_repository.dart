import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';

abstract interface class RequirementReviewRepository {
  Future<List<RequirementReview>> listReviews(ProjectId projectId);

  Future<List<RequirementReview>> saveReview({
    required ProjectId projectId,
    required RequirementReviewChoice choice,
  });
}
