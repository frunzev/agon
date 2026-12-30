import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/file_reading.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/screens/planned_refusal.dart';
import 'file_property_inputs.dart';

void main() {
  test('test_explain_file_reading_property_passes_the_file_on', () async {
    final Random random = seededRandom(100901);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RepositoryFile file = randomRepositoryFile(random);

      final FileReading reading = await explainFileReading(
        Future<RepositoryFile>.value(file),
      );

      expect(reading, (file: file, problem: null));
    }
  });

  test('test_explain_file_reading_property_explains_a_refusal', () async {
    final Random random = seededRandom(100902);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ExplainedRefusal refusal = randomExplainedRefusal(random);

      final FileReading reading = await explainFileReading(
        Future<RepositoryFile>.error(refusal.problem),
      );

      expect(reading, (file: null, problem: refusal.explanation));
    }
  });

  test('test_explain_file_reading_property_hides_no_other_problem', () async {
    final Random random = seededRandom(100903);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FormatException problem = randomUnexplainedProblem(random);

      await expectLater(
        explainFileReading(Future<RepositoryFile>.error(problem)),
        throwsA(same(problem)),
      );
    }
  });
}
