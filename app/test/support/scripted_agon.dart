import 'dart:convert';

import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/agon_action.dart';

import 'app_harness.dart';

const String finishedAgonAnswer = 'All done.';

String writeAgonReply(String speech, List<JsonObject> actions) {
  return '$speech\n```agon\n${jsonEncode(actions)}\n```';
}

final class ScriptedAgon {
  ScriptedAgon({this.lookedUp});

  final Object? lookedUp;
  final List<String> _receivedMessages = <String>[];
  final List<String?> _nextAnswers = <String?>[];
  final List<AgonAction> _lookUps = <AgonAction>[];

  List<String> get receivedMessages => List<String>.of(_receivedMessages);

  List<AgonAction> get lookUps => List<AgonAction>.of(_lookUps);

  void answerNext(String answer) {
    _nextAnswers.add(answer);
  }

  void keepWorking() {
    _nextAnswers.add(null);
  }

  AppDependencies joinTo(AppDependencies base) {
    return replaceRepositories(
      base,
      agonRepository: FakeAgonRepository(
        clock: base.clock,
        answer: _answer,
        lookUp: _lookUp,
      ),
    );
  }

  String? _answer(String message) {
    _receivedMessages.add(message);
    if (_nextAnswers.isEmpty) {
      return finishedAgonAnswer;
    }
    return _nextAnswers.removeAt(0);
  }

  Future<Object?> _lookUp(AgonAction action) async {
    _lookUps.add(action);
    return lookedUp;
  }
}
