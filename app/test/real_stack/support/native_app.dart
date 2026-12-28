import 'dart:ffi';

import 'package:ffi/ffi.dart';

typedef _NativeObject = Pointer<Void>;
typedef _FindByName = _NativeObject Function(Pointer<Utf8> name);
typedef _SendMessage = _NativeObject Function(
  _NativeObject receiver,
  _NativeObject message,
  _NativeObject firstArgument,
  _NativeObject secondArgument,
);

const String _applicationClass = 'NSApplication';
const String _sharedApplicationMessage = 'sharedApplication';
const String _hideMessage = 'hide:';
const String _mainWindowMessage = 'mainWindow';
const String _delegateMessage = 'delegate';
const String _reopenMessage =
    'applicationShouldHandleReopen:hasVisibleWindows:';

final DynamicLibrary _program = DynamicLibrary.process();
final _FindByName _findClass = _program
    .lookupFunction<_FindByName, _FindByName>('objc_getClass');
final _FindByName _findMessage = _program
    .lookupFunction<_FindByName, _FindByName>('sel_registerName');
final _SendMessage _sendMessage = _program
    .lookupFunction<_SendMessage, _SendMessage>('objc_msgSend');

void hideNativeApp() {
  _send(receiver: _findNativeApp(), message: _hideMessage);
}

void reopenNativeApp() {
  final _NativeObject app = _findNativeApp();
  final _NativeObject delegate = _send(
    receiver: app,
    message: _delegateMessage,
  );
  _send(receiver: delegate, message: _reopenMessage, argument: app);
}

bool hasNativeMainWindow() {
  final _NativeObject mainWindow = _send(
    receiver: _findNativeApp(),
    message: _mainWindowMessage,
  );
  return mainWindow != nullptr;
}

_NativeObject _findNativeApp() {
  return _send(
    receiver: _findByName(_findClass, _applicationClass),
    message: _sharedApplicationMessage,
  );
}

_NativeObject _send({
  required _NativeObject receiver,
  required String message,
  _NativeObject? argument,
}) {
  if (receiver == nullptr) {
    throw StateError('No native object can answer $message');
  }
  return _sendMessage(
    receiver,
    _findByName(_findMessage, message),
    argument ?? nullptr,
    nullptr,
  );
}

_NativeObject _findByName(_FindByName find, String name) {
  final Pointer<Utf8> nativeName = name.toNativeUtf8();
  try {
    return find(nativeName);
  } finally {
    malloc.free(nativeName);
  }
}
