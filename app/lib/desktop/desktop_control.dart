import 'dart:async';

import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/secret_store.dart';
import 'package:agent_orchestration/desktop/desktop_control_logging.dart';
import 'package:agent_orchestration/desktop/desktop_question.dart';

const String desktopControlSecretName = 'agon_controls_this_computer';
const String allowedSecret = 'allowed';
const String forbiddenSecret = 'forbidden';

enum DesktopAnswer { approved, denied, withdrawn }

final class DesktopControl extends ChangeNotifier {
  DesktopControl._({required SecretStore store, required bool isAllowed})
    : _store = store,
      _isAllowed = isAllowed;

  static Future<DesktopControl> load(SecretStore store) async {
    final String? storedChoice = await _readChoice(store);
    return DesktopControl._(
      store: store,
      isAllowed: storedChoice == allowedSecret,
    );
  }

  static Future<String?> _readChoice(SecretStore store) async {
    try {
      return await store.readSecret(desktopControlSecretName);
    } on Object catch (problem, stackTrace) {
      logUnreadableDesktopControl(problem, stackTrace);
      return null;
    }
  }

  final SecretStore _store;
  bool _isAllowed;
  int _choiceCount = 0;
  Future<void> _latestSaving = Future<void>.value();
  bool _isTurnedPrivate = false;
  bool _isAtSecretField = false;
  DesktopQuestion? _openQuestion;
  DesktopAnswer? _latestAnswer;
  late Completer<DesktopAnswer> _awaitedAnswer;

  bool get isAllowed => _isAllowed;

  bool get isPrivate => _isTurnedPrivate || _isAtSecretField;

  bool get isAtSecretField => _isAtSecretField;

  DesktopQuestion? get openQuestion => _openQuestion;

  DesktopAnswer? get latestAnswer => _latestAnswer;

  Future<void> allow() async {
    final int choice = _choiceCount += 1;
    await _saveChoice(allowedSecret);
    if (choice == _choiceCount) {
      _isAllowed = true;
      notifyListeners();
    }
  }

  Future<void> forbid() async {
    _choiceCount += 1;
    _isAllowed = false;
    _isAtSecretField = false;
    withdrawQuestion();
    notifyListeners();
    await _saveChoice(forbiddenSecret);
  }

  void turnPrivateOn() {
    _isTurnedPrivate = true;
    withdrawQuestion();
    notifyListeners();
  }

  void turnPrivateOff() {
    _isTurnedPrivate = false;
    notifyListeners();
  }

  void enterSecretField() {
    _isAtSecretField = true;
    withdrawQuestion();
    notifyListeners();
  }

  void leaveSecretField() {
    _isAtSecretField = false;
    notifyListeners();
  }

  Future<DesktopAnswer> ask(DesktopQuestion question) {
    withdrawQuestion();
    final Completer<DesktopAnswer> awaitedAnswer = Completer<DesktopAnswer>();
    _openQuestion = question;
    _awaitedAnswer = awaitedAnswer;
    notifyListeners();
    return awaitedAnswer.future;
  }

  void approve(DesktopQuestion question) {
    if (identical(question, _openQuestion)) {
      _closeQuestion(DesktopAnswer.approved);
    }
  }

  void deny(DesktopQuestion question) {
    if (identical(question, _openQuestion)) {
      _closeQuestion(DesktopAnswer.denied);
    }
  }

  void withdrawQuestion() {
    if (_openQuestion != null) {
      _closeQuestion(DesktopAnswer.withdrawn);
    }
  }

  void _closeQuestion(DesktopAnswer answer) {
    _awaitedAnswer.complete(answer);
    _latestAnswer = answer;
    _openQuestion = null;
    notifyListeners();
  }

  Future<void> _saveChoice(String choice) async {
    final Future<void> earlierSaving = _latestSaving;
    final Completer<void> saved = Completer<void>();
    _latestSaving = saved.future;

    await earlierSaving;
    try {
      await _store.writeSecret(name: desktopControlSecretName, value: choice);
    } finally {
      saved.complete();
    }
  }
}
