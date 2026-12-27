import 'dart:async';

import 'package:agent_orchestration/desktop/agon_pictures.dart';
import 'package:agent_orchestration/desktop/desktop_control.dart';
import 'package:agent_orchestration/desktop/desktop_question.dart';
import 'package:agent_orchestration/desktop/desktop_surface.dart';
import 'package:agent_orchestration/startup/node_startup.dart';
import 'package:agent_orchestration/startup/startup_stage.dart';
import 'package:agent_orchestration/windows/app_window_list.dart';

final class AgonRoundButton {
  AgonRoundButton({
    required NodeStartup startup,
    required DesktopSurface surface,
    required AppWindowList windowList,
  }) : _startup = startup,
       _surface = surface,
       _windowList = windowList;

  final NodeStartup _startup;
  final DesktopSurface _surface;
  final AppWindowList _windowList;
  DesktopControl? _control;
  RoundButtonLook? _look;
  DesktopQuestion? _shownQuestion;

  void start() {
    _surface.listenToRoundButton(_windowList.toggleAgonPopup);
    _startup.addListener(_followStartup);
    _followStartup();
  }

  void _followStartup() {
    final StartupStage stage = _startup.stage;
    final DesktopControl? control = stage is StartupFinished
        ? stage.started.dependencies.desktopGate?.control
        : null;

    _control?.removeListener(_followControl);
    _control = control;
    control?.addListener(_followControl);
    _followControl();
  }

  void _followControl() {
    _showLook(_chooseLook());
    _showQuestion(_control?.openQuestion);
  }

  RoundButtonLook? _chooseLook() {
    final DesktopControl? control = _control;
    if (control == null || !control.isAllowed) {
      return null;
    }
    return control.isPrivate ? RoundButtonLook.private : RoundButtonLook.ready;
  }

  void _showLook(RoundButtonLook? look) {
    final RoundButtonLook? earlierLook = _look;
    if (look == earlierLook) {
      return;
    }

    _look = look;
    if (look == null) {
      _windowList.closeAgonPopup();
      unawaited(_surface.hideRoundButton());
      return;
    }
    unawaited(_draw(look));
    if (earlierLook == null) {
      unawaited(_surface.askForAccess());
    }
  }

  Future<void> _draw(RoundButtonLook look) async {
    final AgonPictures pictures = await drawAgonPictures(look);
    if (look == _look) {
      await _surface.showRoundButton(pictures);
    }
  }

  void _showQuestion(DesktopQuestion? question) {
    if (identical(question, _shownQuestion)) {
      return;
    }

    _shownQuestion = question;
    if (question != null) {
      _windowList.openAgonPopup();
    } else if (_control?.latestAnswer == DesktopAnswer.approved) {
      _windowList.closeAgonPopup();
    }
  }
}
