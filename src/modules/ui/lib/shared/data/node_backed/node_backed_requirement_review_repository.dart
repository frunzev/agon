import 'package:agent_orchestration/shared/bridge/codecs/requirement_review_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/requirement_review_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/requirement_review_repository.dart';

final class NodeBackedRequirementReviewRepository
    implements RequirementReviewRepository {
  const NodeBackedRequirementReviewRepository({required this.channel});

  final NodeCommandChannel channel;

  @override
  Future<List<RequirementReview>> listReviews(ProjectId projectId) async {
    final List<node.RequirementReviewValue> values = await executeNodeCommand(
      channel,
      ListRequirementReviewsCommand(projectId: projectId),
    );
    return mapRequirementReviewsFromNode(values);
  }

  @override
  Future<List<RequirementReview>> saveReview({
    required ProjectId projectId,
    required RequirementReviewChoice choice,
  }) async {
    final List<node.RequirementReviewValue> values = await executeNodeCommand(
      channel,
      SetRequirementReviewCommand(
        projectId: projectId,
        choice: mapRequirementReviewChoiceToNode(choice),
      ),
    );
    return mapRequirementReviewsFromNode(values);
  }
}

List<RequirementReview> mapRequirementReviewsFromNode(
  List<node.RequirementReviewValue> values,
) {
  final List<RequirementReview> reviews = <RequirementReview>[];
  for (final node.RequirementReviewValue value in values) {
    reviews.add(
      RequirementReview(
        key: RequirementKey(
          repositoryAddress: value.repositoryAddress,
          feature: value.feature,
          scenario: value.scenario,
        ),
        importance: _mapImportanceFromNode(value.importance),
        isApproved: value.approval != null,
      ),
    );
  }
  return List<RequirementReview>.unmodifiable(reviews);
}

node.RequirementReviewChoiceValue mapRequirementReviewChoiceToNode(
  RequirementReviewChoice choice,
) {
  final RequirementImportance? importance = choice.importance;
  return node.RequirementReviewChoiceValue(
    repositoryAddress: choice.key.repositoryAddress,
    feature: choice.key.feature,
    scenario: choice.key.scenario,
    importance: importance == null
        ? null
        : node.RequirementImportanceValue.values.byName(importance.name),
    approved: choice.approved,
  );
}

RequirementImportance? _mapImportanceFromNode(
  node.RequirementImportanceValue? importance,
) {
  if (importance == null) {
    return null;
  }
  return RequirementImportance.values.byName(importance.name);
}
