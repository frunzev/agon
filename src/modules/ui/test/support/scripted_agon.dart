import 'dart:convert';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';

import 'app_harness.dart';
import 'fakes.dart';

const String finishedAgonAnswer = 'All done.';

String writeAgonReply(String speech, List<JsonObject> actions) {
  return '$speech\n```agon\n${jsonEncode(actions)}\n```';
}

String writeAgonQuestion(String question, List<String> answers) {
  return '$question\n```answers\n${answers.join('\n')}\n```';
}

final class ScriptedAgon {
  ScriptedAgon({this.lookedUp});

  Object? lookedUp;
  String? sendingProblem;
  PeopleFacingRefusal? lookUpProblem;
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
        chatRepository: base.chatRepository,
        workspaceRepository: base.workspaceRepository,
      ),
    );
  }

  String? _answer(String message) {
    final String? problem = sendingProblem;
    if (problem != null) {
      throw PeopleFacingRefusal(problem);
    }
    _receivedMessages.add(message);
    if (_nextAnswers.isEmpty) {
      return finishedAgonAnswer;
    }
    return _nextAnswers.removeAt(0);
  }

  Future<Object?> _lookUp(AgonAction action) async {
    _lookUps.add(action);
    final PeopleFacingRefusal? problem = lookUpProblem;
    if (problem != null) {
      throw problem;
    }
    return lookedUp;
  }
}
