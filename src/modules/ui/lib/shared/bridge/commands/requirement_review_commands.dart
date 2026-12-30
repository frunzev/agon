import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/requirement_review_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

const String _projectIdField = 'project_id';
const String _choiceField = 'choice';

final class ListRequirementReviewsCommand
    implements NodeCommand<List<RequirementReviewValue>> {
  const ListRequirementReviewsCommand({required this.projectId});

  final ProjectId projectId;

  @override
  String get name => 'list_requirement_reviews';

  @override
  JsonObject get arguments {
    return <String, Object?>{_projectIdField: projectId.value};
  }

  @override
  List<RequirementReviewValue> decodeReply(Object? okValue) {
    return decodeList(okValue, RequirementReviewValue.fromJson);
  }
}

final class SetRequirementReviewCommand
    implements NodeCommand<List<RequirementReviewValue>> {
  const SetRequirementReviewCommand({
    required this.projectId,
    required this.choice,
  });

  final ProjectId projectId;
  final RequirementReviewChoiceValue choice;

  @override
  String get name => 'set_requirement_review';

  @override
  JsonObject get arguments {
    return <String, Object?>{
      _projectIdField: projectId.value,
      _choiceField: choice.toJson(),
    };
  }

  @override
  List<RequirementReviewValue> decodeReply(Object? okValue) {
    return decodeList(okValue, RequirementReviewValue.fromJson);
  }
}
