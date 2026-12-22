import 'package:agent_orchestration/bridge/codecs/requirement_review_values.dart'
    as node;
import 'package:agent_orchestration/bridge/commands/requirement_review_commands.dart'
    as node;
import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/requirement_review.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/data/repository/requirement_review_repository.dart';

final class NodeBackedRequirementReviewRepository
    implements RequirementReviewRepository {
  const NodeBackedRequirementReviewRepository({required this.channel});

  final NodeCommandChannel channel;

  @override
  Future<List<RequirementReview>> listReviews(ProjectId projectId) async {
    final List<node.RequirementReviewValue> values = await executeNodeCommand(
      channel,
      node.ListRequirementReviewsCommand(projectId: projectId),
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
      node.SetRequirementReviewCommand(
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
    final node.RequirementApprovalValue? approval = value.approval;
    reviews.add(
      RequirementReview(
        key: RequirementKey(
          repositoryAddress: value.repositoryAddress,
          feature: value.feature,
          scenario: value.scenario,
        ),
        importance: _mapImportanceFromNode(value.importance),
        approval: approval == null
            ? null
            : RequirementApproval(
                approvedBy: DeviceId(approval.approvedBy),
                approvedAt: approval.approvedAt,
              ),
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
