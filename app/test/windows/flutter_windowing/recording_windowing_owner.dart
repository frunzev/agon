import 'dart:ffi' show Pointer, Void;
import 'dart:ui' show FlutterView;

import 'package:agent_orchestration/windows/native_windows.dart';
import 'package:flutter/src/widgets/_window.dart';
import 'package:flutter/src/widgets/_window_macos.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

base class RecordingWindowController extends RegularWindowController {
  RecordingWindowController({
    required this.delegate,
    required this.shape,
    required FlutterView view,
  }) : super.empty() {
    rootView = view;
  }

  final RegularWindowControllerDelegate delegate;
  final NativeWindowShape shape;
  final List<String> requests = <String>[];
  bool isDisposed = false;

  @override
  void setMinimized(bool minimized) {
    requests.add('minimized: $minimized');
  }

  @override
  void activate() {
    requests.add('activate');
  }

  @override
  void dispose() {
    isDisposed = true;
    super.dispose();
  }

  @override
  Object? noSuchMethod(Invocation invocation) {
    throw UnsupportedError('No test needs ${invocation.memberName}');
  }
}

final class RecordingMacWindowController extends RecordingWindowController
    implements WindowControllerMacOS {
  RecordingMacWindowController({
    required super.delegate,
    required super.shape,
    required super.view,
    required this.windowAddress,
  });

  final int windowAddress;

  @override
  Pointer<Void> get windowHandle => Pointer<Void>.fromAddress(windowAddress);
}

NativeWindowShape _readShape({
  required String? title,
  required Size? size,
  required BoxConstraints? constraints,
}) {
  return NativeWindowShape(
    title: title!,
    size: size!,
    smallestSize: constraints!.smallest,
  );
}

final class RecordingWindowingOwner extends Fake implements WindowingOwner {
  RecordingWindowingOwner(this.view);

  final FlutterView view;
  final List<RecordingWindowController> opened = <RecordingWindowController>[];

  @override
  RegularWindowController createRegularWindowController({
    required RegularWindowControllerDelegate delegate,
    required bool resizable,
    Size? size,
    BoxConstraints? constraints,
    String? title,
  }) {
    final RecordingWindowController controller = RecordingWindowController(
      delegate: delegate,
      shape: _readShape(title: title, size: size, constraints: constraints),
      view: view,
    );
    opened.add(controller);
    return controller;
  }
}

final class RecordingMacWindowingOwner extends RecordingWindowingOwner {
  RecordingMacWindowingOwner(super.view, {required this.windowAddress});

  final int windowAddress;

  @override
  RegularWindowController createRegularWindowController({
    required RegularWindowControllerDelegate delegate,
    required bool resizable,
    Size? size,
    BoxConstraints? constraints,
    String? title,
  }) {
    final RecordingMacWindowController controller =
        RecordingMacWindowController(
          delegate: delegate,
          shape: _readShape(
            title: title,
            size: size,
            constraints: constraints,
          ),
          view: view,
          windowAddress: windowAddress,
        );
    opened.add(controller);
    return controller;
  }
}
