import 'dart:async';

import 'package:flutter/foundation.dart';

Future<void> waitUntil(Listenable source, ValueGetter<bool> isReached) async {
  if (isReached()) {
    return;
  }

  final Completer<void> reached = Completer<void>();
  void checkAgain() {
    if (!reached.isCompleted && isReached()) {
      reached.complete();
    }
  }

  source.addListener(checkAgain);
  try {
    await reached.future;
  } finally {
    source.removeListener(checkAgain);
  }
}
