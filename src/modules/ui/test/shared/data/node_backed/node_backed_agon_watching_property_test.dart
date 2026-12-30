import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/agon_repository_rig.dart';
import 'support/instant_polling_repositories.dart';

const int _chatIterations = 10;
const int _fewestLoads = 2;
const int _loadVariety = 3;

void main() {
  test('test_load_property_only_the_newest_chat_is_watched', () async {
    final Random random = seededRandom(281227);
    for (int i = 0; i < _chatIterations; i += 1) {
      final AgonRepositoryRig rig = AgonRepositoryRig(random);
      final int loadCount = _fewestLoads + random.nextInt(_loadVariety);
      rig.simulated.startChat(randomAgonMessage(random));
      await Future.wait(<Future<void>>[
        for (int load = 0; load < loadCount; load += 1) rig.agon.load(),
      ]);

      rig.simulated.startChat(randomAgonMessage(random));
      await rig.agon.load();
      await settleLivePolling();
      rig.simulated.watchedRunIds.clear();
      await settleLivePolling();

      final Object? newestRunId = rig.simulated.chat!['run_id'];
      expect(rig.simulated.watchedRunIds, <Object?>{newestRunId});
      await rig.close();
    }
  });
}
