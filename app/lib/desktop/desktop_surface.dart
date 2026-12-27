import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/desktop/agon_pictures.dart';

abstract interface class DesktopSurface {
  void listenToRoundButton(VoidCallback onPressed);

  Future<void> showRoundButton(AgonPictures pictures);

  Future<void> hideRoundButton();

  Future<void> askForAccess();
}
