import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/requirement_review_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/bridge/commands/requirement_review_commands.dart';

import '../../../support/random_inputs.dart';
import 'command_shape.dart';
import 'random_moments.dart';
import 'random_typed_values.dart';

const int _largestReviewCount = 4;

const List<CommandShape> requirementReviewCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'list_requirement_reviews',
    argumentFields: <String>{'project_id'},
    buildCommand: _buildListReviews,
    buildReplyJson: randomRequirementReviewsJson,
    encodeReply: encodeListReply,
  ),
  CommandShape(
    commandName: 'set_requirement_review',
    argumentFields: <String>{'project_id', 'choice'},
    buildCommand: _buildSetReview,
    buildReplyJson: randomRequirementReviewsJson,
    encodeReply: encodeListReply,
  ),
];

NodeCommand<Object?> _buildListReviews(Random random) {
  return ListRequirementReviewsCommand(projectId: randomProjectId(random));
}

NodeCommand<Object?> _buildSetReview(Random random) {
  return SetRequirementReviewCommand(
    projectId: randomProjectId(random),
    choice: RequirementReviewChoiceValue(
      repositoryAddress: randomText(random),
      feature: randomText(random),
      scenario: randomText(random),
      importance: _randomImportance(random),
      approved: random.nextBool(),
    ),
  );
}

RequirementImportanceValue? _randomImportance(Random random) {
  final int choice = random.nextInt(
    RequirementImportanceValue.values.length + 1,
  );
  if (choice == RequirementImportanceValue.values.length) {
    return null;
  }
  return RequirementImportanceValue.values[choice];
}

Object? randomRequirementReviewsJson(Random random) {
  final int count = random.nextInt(_largestReviewCount);
  return <Object?>[
    for (int i = 0; i < count; i += 1) _randomReviewJson(random),
  ];
}

JsonObject _randomReviewJson(Random random) {
  final RequirementImportanceValue? importance = _randomImportance(random);
  return <String, Object?>{
    'repository_address': randomText(random),
    'feature': randomText(random),
    'scenario': randomText(random),
    'importance': importance?.wireName,
    'approval': random.nextBool()
        ? <String, Object?>{
            'approved_by': randomText(random),
            'approved_at': encodeMoment(randomPreciseUtcMoment(random)),
          }
        : null,
  };
}
