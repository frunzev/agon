import 'dart:math';

import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/runner_repository_rig.dart';

void main() {
  test(
    'test_build_runner_image_property_a_runner_loses_its_problems',
    () async {
      final Random random = seededRandom(81269);

      for (int i = 0; i < propertyIterations; i += 1) {
        final RunnerRig rig = buildRunnerRig(random);
        final NodeBackedRunnerRepository repository = rig.repository;
        await repository.load();

        if (repository.findThisDeviceOffers() == null) {
          await expectLater(repository.buildRunnerImage(), throwsStateError);
        } else {
          await repository.buildRunnerImage();
          for (final PlaceOffer offer in repository.findThisDeviceOffers()!) {
            expect(offer.problem, isNull);
          }
        }

        expect(repository.findThisRunnerProblem(), isNull);
        closeRunnerRig(rig);
      }
    },
  );
}
