import 'dart:async';

import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/desktop/voice.dart';
import 'package:flutter/foundation.dart';

final class PretendVoice implements Voice {
  String? refusal;
  Completer<void>? slowStart;
  int startCount = 0;
  ValueChanged<String>? _onHeard;
  ValueChanged<String>? _onFailed;

  bool get isListening => _onHeard != null;

  void hear(String text) {
    _onHeard!(text);
  }

  void fail(String problem) {
    _onFailed!(problem);
  }

  @override
  Future<void> startListening({
    required ValueChanged<String> onHeard,
    required ValueChanged<String> onFailed,
  }) async {
    startCount += 1;
    final String? problem = refusal;
    if (problem != null) {
      throw PeopleFacingRefusal(problem);
    }
    await slowStart?.future;
    _onHeard = onHeard;
    _onFailed = onFailed;
  }

  @override
  Future<void> stopListening() async {
    _onHeard = null;
    _onFailed = null;
  }
}
