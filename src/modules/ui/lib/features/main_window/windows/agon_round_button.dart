import 'dart:async';

import 'package:agent_orchestration/features/main_window/startup/api.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:agent_orchestration/shared/desktop/agon_pictures.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question.dart';
import 'package:agent_orchestration/shared/desktop/desktop_surface.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:flutter/widgets.dart';

typedef _ShownButton = ({RoundButtonLook look, AppColors colors});

AppColors _chooseColors(Appearance appearance) {
  final Brightness ofDevice =
      WidgetsBinding.instance.platformDispatcher.platformBrightness;
  final Brightness shown = switch (appearance) {
    Appearance.dark => Brightness.dark,
    Appearance.light => Brightness.light,
    Appearance.sameAsDevice => ofDevice,
  };
  return switch (shown) {
    Brightness.dark => darkAppColors,
    Brightness.light => lightAppColors,
  };
}

final class AgonRoundButton with WidgetsBindingObserver {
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
  AppearanceSetting? _appearanceSetting;
  _ShownButton? _button;
  DesktopQuestion? _shownQuestion;

  void start() {
    WidgetsBinding.instance.addObserver(this);
    _surface.listenToRoundButton(_windowList.toggleAgonPopup);
    _startup.addListener(_followStartup);
    _followStartup();
  }

  @override
  void didChangePlatformBrightness() {
    _followChange();
  }

  void _followStartup() {
    final StartupStage stage = _startup.stage;
    final AppDependencies? dependencies = stage is StartupFinished
        ? stage.started.dependencies
        : null;

    _control?.removeListener(_followChange);
    _appearanceSetting?.removeListener(_followChange);
    _control = dependencies?.desktopGate?.control;
    _appearanceSetting = dependencies?.appearanceSetting;
    _control?.addListener(_followChange);
    _appearanceSetting?.addListener(_followChange);
    _followChange();
  }

  void _followChange() {
    _showButton(_chooseButton());
    _showQuestion(_control?.openQuestion);
  }

  _ShownButton? _chooseButton() {
    final DesktopControl? control = _control;
    final AppearanceSetting? appearanceSetting = _appearanceSetting;
    if (control == null || appearanceSetting == null || !control.isAllowed) {
      return null;
    }
    return (
      look: control.isPrivate
          ? RoundButtonLook.private
          : RoundButtonLook.ready,
      colors: _chooseColors(appearanceSetting.appearance),
    );
  }

  void _showButton(_ShownButton? button) {
    final _ShownButton? earlierButton = _button;
    if (button == earlierButton) {
      return;
    }

    _button = button;
    if (button == null) {
      _windowList.closeAgonPopup();
      unawaited(_surface.hideRoundButton());
      return;
    }
    unawaited(_draw(button));
    if (earlierButton == null) {
      unawaited(_surface.askForAccess());
    }
  }

  Future<void> _draw(_ShownButton button) async {
    final AgonPictures pictures = await drawAgonPictures(
      button.look,
      button.colors,
    );
    if (button == _button) {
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
