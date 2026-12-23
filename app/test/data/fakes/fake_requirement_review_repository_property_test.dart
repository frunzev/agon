import 'package:agent_orchestration/data/fakes.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../support/requirement_review_repository_properties.dart';

void main() {
  test(
    'test_save_review_property_fake_keeps_the_last_choice_of_each_project',
    () async {
      await expectKeepsTheLastChoiceOfEachProject(
        seededRandom(730201),
        buildRepository: FakeRequirementReviewRepository.new,
      );
    },
  );
}
