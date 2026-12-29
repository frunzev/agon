import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

const List<MethodChannel> _platformQuestionChannels = <MethodChannel>[
  SystemChannels.platform,
  SystemChannels.processText,
];

Future<Object?> _answerNothing(MethodCall question) async => null;

void _answerPlatformQuestionsAtOnce() {
  if (BindingBase.debugBindingType() == null) {
    return;
  }

  final TestDefaultBinaryMessenger messenger =
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;
  for (final MethodChannel channel in _platformQuestionChannels) {
    messenger.setMockMethodCallHandler(channel, _answerNothing);
  }
}

Future<void> testExecutable(FutureOr<void> Function() testMain) async {
  setUp(_answerPlatformQuestionsAtOnce);
  await testMain();
}
