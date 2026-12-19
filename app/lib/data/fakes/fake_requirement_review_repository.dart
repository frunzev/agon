import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/requirement_review.dart';
import 'package:agent_orchestration/data/repository/requirement_review_repository.dart';

final class FakeRequirementReviewRepository
    implements RequirementReviewRepository {
  FakeRequirementReviewRepository({
    required this.currentDeviceId,
    required this.clock,
  });

  final DeviceId currentDeviceId;
  final Clock clock;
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
      approver: currentDeviceId,
      now: clock.now(),
    );
    _reviews[projectId] = reviews;
    return reviews;
  }
}
