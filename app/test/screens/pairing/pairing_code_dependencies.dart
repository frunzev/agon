import 'dart:math';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/gallery/gallery_pairing.dart';
import 'package:agent_orchestration/data/models/pairing.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

Size randomPairingWindowSize(Random random) {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  return Size(width, pickOne(random, <double>[phoneHeight, desktopHeight]));
}

AppDependencies buildPairingCodeDependencies({
  required PairingSession session,
  required PairingRequest? request,
  required Duration elapsed,
}) {
  final AppDependencies base = buildGalleryDependencies();
  return replaceRepositories(
    base,
    pairingRepository: FakePairingRepository(
      session: session,
      request: request,
      clock: FixedClock(galleryNow.add(elapsed)),
      deviceRepository: base.deviceRepository as FakeDeviceRepository,
      joinOutcome: galleryPairingOutcome,
      startedPairingRendezvousProblem: null,
    ),
  );
}
