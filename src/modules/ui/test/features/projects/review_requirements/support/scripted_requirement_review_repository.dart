import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/data/repository/requirement_review_repository.dart';

import '../../../../support/fakes.dart';
import '../../../../support/screens/held_save_repositories.dart';
import '../../../../support/screens/planned_refusal.dart';

final class ScriptedRequirementReviewRepository
    implements RequirementReviewRepository {
  final FakeRequirementReviewRepository _stored =
      FakeRequirementReviewRepository();
  final PlannedRefusal saveRefusal = PlannedRefusal();
  final SaveHold saveHold = SaveHold();

  @override
  Future<List<RequirementReview>> listReviews(ProjectId projectId) {
    return _stored.listReviews(projectId);
  }

  @override
  Future<List<RequirementReview>> saveReview({
    required ProjectId projectId,
    required RequirementReviewChoice choice,
  }) {
    return saveHold.waitThenSave(
      () => saveRefusal.refuseOr(
        () => _stored.saveReview(projectId: projectId, choice: choice),
      ),
    );
  }
}
