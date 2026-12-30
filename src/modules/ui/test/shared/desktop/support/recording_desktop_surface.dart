import 'package:agent_orchestration/shared/desktop/agon_pictures.dart';
import 'package:agent_orchestration/shared/desktop/desktop_surface.dart';
import 'package:flutter/foundation.dart';

final class RecordingDesktopSurface implements DesktopSurface {
  AgonPictures? shownPictures;
  int accessRequests = 0;
  late VoidCallback _onPressed;

  bool get showsRoundButton => shownPictures != null;

  void pressRoundButton() {
    _onPressed();
  }

  @override
  void listenToRoundButton(VoidCallback onPressed) {
    _onPressed = onPressed;
  }

  @override
  Future<void> showRoundButton(AgonPictures pictures) async {
    shownPictures = pictures;
  }

  @override
  Future<void> hideRoundButton() async {
    shownPictures = null;
  }

  @override
  Future<void> askForAccess() async {
    accessRequests += 1;
  }
}
