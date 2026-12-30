import 'dart:ffi' show Pointer, Void;
import 'dart:ui' show FlutterView;

import 'package:agent_orchestration/features/main_window/windows/native_windows.dart';
import 'package:flutter/src/widgets/_window.dart';
import 'package:flutter/src/widgets/_window_linux.dart';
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
  void destroy() {
    requests.add('destroy');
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

base class RecordingAddressedController extends RecordingWindowController {
  RecordingAddressedController({
    required super.delegate,
    required super.shape,
    required super.view,
    required int windowAddress,
  }) : handle = Pointer<Void>.fromAddress(windowAddress);

  final Pointer<Void> handle;
}

final class RecordingMacWindowController extends RecordingAddressedController
    implements WindowControllerMacOS {
  RecordingMacWindowController({
    required super.delegate,
    required super.shape,
    required super.view,
    required super.windowAddress,
  });

  @override
  Pointer<Void> get windowHandle => handle;
}

final class RecordingLinuxWindowController extends RecordingAddressedController
    implements WindowControllerLinux {
  RecordingLinuxWindowController({
    required super.delegate,
    required super.shape,
    required super.view,
    required super.windowAddress,
  });

  @override
  Pointer<Void> get windowHandle => handle;
}

final class RecordingWindowingOwner extends Fake implements WindowingOwner {
  RecordingWindowingOwner(this.view);

  final FlutterView view;
  final List<RecordingWindowController> opened = <RecordingWindowController>[];

  RecordingWindowController buildController(
    RegularWindowControllerDelegate delegate,
    NativeWindowShape shape,
  ) {
    return RecordingWindowController(
      delegate: delegate,
      shape: shape,
      view: view,
    );
  }

  @override
  RegularWindowController createRegularWindowController({
    required RegularWindowControllerDelegate delegate,
    required bool resizable,
    Size? size,
    BoxConstraints? constraints,
    String? title,
  }) {
    final RecordingWindowController controller = buildController(
      delegate,
      NativeWindowShape(
        title: title!,
        size: size!,
        smallestSize: constraints!.smallest,
      ),
    );
    opened.add(controller);
    return controller;
  }
}

final class RecordingMacWindowingOwner extends RecordingWindowingOwner {
  RecordingMacWindowingOwner(super.view, {required this.windowAddress});

  final int windowAddress;

  @override
  RecordingWindowController buildController(
    RegularWindowControllerDelegate delegate,
    NativeWindowShape shape,
  ) {
    return RecordingMacWindowController(
      delegate: delegate,
      shape: shape,
      view: view,
      windowAddress: windowAddress,
    );
  }
}

final class RecordingLinuxWindowingOwner extends RecordingWindowingOwner {
  RecordingLinuxWindowingOwner(super.view, {required this.windowAddress});

  final int windowAddress;

  @override
  RecordingWindowController buildController(
    RegularWindowControllerDelegate delegate,
    NativeWindowShape shape,
  ) {
    return RecordingLinuxWindowController(
      delegate: delegate,
      shape: shape,
      view: view,
      windowAddress: windowAddress,
    );
  }
}
