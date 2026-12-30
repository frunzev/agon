import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agon_progress.dart';
import 'package:agent_orchestration/shared/storage.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../../support/random_inputs.dart';

const int _mostItems = 5;

void main() {
  test('test_save_progress_property_round_trips', () async {
    final Random random = seededRandom(2747501);
    SharedPreferences.setMockInitialValues(<String, Object>{});
    const SharedPreferencesAgonProgressStore Function() openStore =
        SharedPreferencesAgonProgressStore.new;
    final SharedPreferencesAgonProgressStore store = openStore();
    expect(await store.readProgress(), isNull);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Duration partOfASecond = Duration(
        microseconds: random.nextInt(Duration.microsecondsPerSecond),
      );
      final AgonProgress progress = AgonProgress(
        askedAt: randomUtcMoment(random).add(partOfASecond),
        doneItemIds: <String?>[
          for (int item = random.nextInt(_mostItems); item > 0; item -= 1)
            if (random.nextBool()) randomText(random) else null,
        ],
      );

      final bool isSaved = await store.saveProgress(progress);

      final AgonProgress readProgress = (await openStore().readProgress())!;
      expect(isSaved, isTrue);
      expect(readProgress.askedAt, progress.askedAt);
      expect(readProgress.doneItemIds, progress.doneItemIds);
    }
  });
}
