import 'package:flutter/foundation.dart';

abstract interface class Voice {
  Future<void> startListening({
    required ValueChanged<String> onHeard,
    required ValueChanged<String> onFailed,
  });

  Future<void> stopListening();
}
