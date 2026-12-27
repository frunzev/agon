import 'dart:async';

import 'package:flutter/src/widgets/_window.dart';
import 'package:flutter/src/widgets/_window_linux.dart';
import 'package:flutter/src/widgets/_window_macos.dart';
import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/windows/native_windows.dart';
import 'package:agent_orchestration/windows/window_channel.dart';

const String _keepOnTopMethod = 'keepOnTop';
const String _stopKeepingOnTopMethod = 'stopKeepingOnTop';
const String _showAsPopupMethod = 'showAsPopup';
const String _windowArgument = 'window';

final class FlutterNativeWindows implements NativeWindows {
  @override
  NativeWindow openWindow({
    required NativeWindowShape shape,
    required ClosedWindowListener onClosed,
  }) {
    return FlutterNativeWindow(shape: shape, onClosed: onClosed);
  }

  @override
  Widget arrangeWindows(List<Widget> windowViews) {
    return ViewCollection(views: windowViews);
  }
}

final class FlutterNativeWindow
    with RegularWindowControllerDelegate
    implements NativeWindow {
  FlutterNativeWindow({
    required NativeWindowShape shape,
    required ClosedWindowListener onClosed,
  }) : _onClosed = onClosed {
    _controller = RegularWindowController(
      size: shape.size,
      constraints: BoxConstraints(
        minWidth: shape.smallestSize.width,
        minHeight: shape.smallestSize.height,
      ),
      title: shape.title,
      delegate: this,
    );
  }

  final ClosedWindowListener _onClosed;
  late final RegularWindowController _controller;

  @override
  Widget showContent(Widget content) {
    return RegularWindow(controller: _controller, child: content);
  }

  @override
  void bringToFront() {
    _controller.setMinimized(false);
    _controller.activate();
  }

  @override
  void showAsPopup() {
    _changeNativeWindow(_showAsPopupMethod);
  }

  @override
  void close() {
    _controller.destroy();
  }

  @override
  void keepOnTop() {
    _changeNativeWindow(_keepOnTopMethod);
  }

  @override
  void stopKeepingOnTop() {
    _changeNativeWindow(_stopKeepingOnTopMethod);
  }

  @override
  void onWindowDestroyed() {
    super.onWindowDestroyed();
    _onClosed(this);
    WidgetsBinding.instance.addPostFrameCallback(_disposeController);
  }

  void _disposeController(Duration _) {
    _controller.dispose();
  }

  void _changeNativeWindow(String method) {
    unawaited(
      windowChannel.invokeMethod<void>(method, <String, Object>{
        _windowArgument: _readWindowAddress(),
      }),
    );
  }

  int _readWindowAddress() {
    final Object controller = _controller;
    return switch (controller) {
      WindowControllerMacOS() => controller.windowHandle.address,
      WindowControllerLinux() => controller.windowHandle.address,
      _ => throw UnsupportedError('No window lies on top on this system'),
    };
  }
}
