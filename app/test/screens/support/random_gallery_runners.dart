import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_runners.dart';
import 'package:agent_orchestration/data/models/runner.dart';

List<Runner> pickRandomGalleryRunners(Random random) {
  return <Runner>[
    for (final Runner runner in galleryRunners)
      if (random.nextBool()) runner,
  ];
}
