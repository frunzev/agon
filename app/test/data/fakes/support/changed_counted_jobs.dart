import 'dart:math';

import 'job_inputs.dart';

const int _largestChangeCount = 5;

typedef ChangedJobs = ({CountedJobs counted, int changeCount});

CountedJobs buildRandomCountedJobs(Random random) {
  return buildCountedJobRepository(random, randomStoredRecords(random));
}

Future<ChangedJobs> changeRandomCountedJobs(Random random) async {
  final CountedJobs counted = buildRandomCountedJobs(random);
  final int changeCount = random.nextInt(_largestChangeCount);
  for (int change = 0; change < changeCount; change += 1) {
    await changeRandomJobValidly(random, counted);
  }
  return (counted: counted, changeCount: changeCount);
}
