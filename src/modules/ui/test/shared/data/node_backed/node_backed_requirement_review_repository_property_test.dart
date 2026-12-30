import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/requirement_review_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/requirement_review_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../features/projects/review_requirements/support/random_review_choices.dart';
import '../../../support/random_inputs.dart';
import '../support/requirement_review_repository_properties.dart';
import 'support/simulated_node_replies.dart';
import 'support/simulated_review_node.dart';

RequirementReviewRepository _buildRepository() {
  return NodeBackedRequirementReviewRepository(
    channel: buildSimulatedChannel(SimulatedReviewNode().answer),
  );
}

void main() {
  test(
    'test_save_review_property_node_keeps_the_last_choice_of_each_project',
    () async {
      await expectKeepsTheLastChoiceOfEachProject(
        seededRandom(730301),
        buildRepository: _buildRepository,
      );
    },
  );

  test('test_save_review_property_node_refusals_reach_the_caller', () async {
    final Random random = seededRandom(730302);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SimulatedReviewNode simulated = SimulatedReviewNode();
      final NodeBackedRequirementReviewRepository repository =
          NodeBackedRequirementReviewRepository(
            channel: buildSimulatedChannel(simulated.answer),
          );
      final ProjectId projectId = ProjectId(randomText(random));
      final Matcher refuses = throwsA(
        isA<StateError>().having(
          (StateError problem) => problem.message,
          'message',
          simulatedOutageMessage,
        ),
      );
      simulated.goOffline();

      await expectLater(repository.listReviews(projectId), refuses);
      await expectLater(
        repository.saveReview(
          projectId: projectId,
          choice: randomReviewChoice(random),
        ),
        refuses,
      );
    }
  });

  test('test_map_requirement_review_choice_to_node_property_keeps_it', () {
    final Random random = seededRandom(730303);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementReviewChoice choice = randomReviewChoice(random);

      final node.RequirementReviewChoiceValue mapped =
          mapRequirementReviewChoiceToNode(choice);

      expect(mapped.repositoryAddress, choice.key.repositoryAddress);
      expect(mapped.feature, choice.key.feature);
      expect(mapped.scenario, choice.key.scenario);
      expect(mapped.importance?.name, choice.importance?.name);
      expect(mapped.approved, choice.approved);
    }
  });
}
