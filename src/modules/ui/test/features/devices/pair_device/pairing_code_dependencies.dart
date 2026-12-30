import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/fixed_clock.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_pairing.dart';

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
    ),
  );
}
