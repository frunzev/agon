import 'dart:math';

import 'package:agent_orchestration/data/models/runner.dart';

import '../../support/gallery/gallery_runners.dart';

List<Runner> pickRandomGalleryRunners(Random random) {
  return <Runner>[
    for (final Runner runner in galleryRunners)
      if (random.nextBool()) runner,
  ];
}
