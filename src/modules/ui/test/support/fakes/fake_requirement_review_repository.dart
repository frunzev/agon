import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/data/repository/requirement_review_repository.dart';

import '../rules/requirement_review_choices.dart';

final class FakeRequirementReviewRepository
    implements RequirementReviewRepository {
  final Map<ProjectId, List<RequirementReview>> _reviews =
      <ProjectId, List<RequirementReview>>{};

  @override
  Future<List<RequirementReview>> listReviews(ProjectId projectId) async {
    return _reviews[projectId] ?? const <RequirementReview>[];
  }

  @override
  Future<List<RequirementReview>> saveReview({
    required ProjectId projectId,
    required RequirementReviewChoice choice,
  }) async {
    final List<RequirementReview> reviews = applyRequirementReviewChoice(
      reviews: _reviews[projectId] ?? const <RequirementReview>[],
      choice: choice,
    );
    _reviews[projectId] = reviews;
    return reviews;
  }
}
