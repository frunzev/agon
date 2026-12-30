import 'package:agent_orchestration/shared/desktop/agon_pictures.dart';
import 'package:flutter/foundation.dart';

abstract interface class DesktopSurface {
  void listenToRoundButton(VoidCallback onPressed);

  Future<void> showRoundButton(AgonPictures pictures);

  Future<void> hideRoundButton();

  Future<void> askForAccess();
}
