import 'dart:convert';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';

import '../../../bridge/support/scripted_node_transport.dart';

const String openLoginProblem = 'a login is already open';
const String loginPrompt = 'Paste code here if prompted >';
const String _containerPlace = 'container';
const String _runningState = 'running';
const String _claudeKind = 'claude_code';
const Map<String, String> _loginCommands = <String, String>{
  'claude_code container': 'claude setup-token',
  'claude_code local_process': 'claude auth login',
  'codex local_process': 'codex login',
  'codex container': 'codex login --device-auth',
  'gemini_cli local_process': 'gemini',
};
const String _blankKeyProblem =
    'the Claude Code token or API key cannot be empty';
const String _brokenKeyProblem =
    'the token or API key cannot have spaces or line breaks';
final RegExp _surroundingWhitespace = RegExp(
  r'^\p{White_Space}+|\p{White_Space}+$',
  unicode: true,
);
final RegExp _breakingCharacters = RegExp(
  r'[\p{White_Space}\p{Cc}]',
  unicode: true,
);

final class SimulatedAgentLoginNode {
  String claudeLogin = 'not_logged_in';
  String codexLogin = 'not_logged_in';
  String geminiLogin = 'not_logged_in';
  String? containerCredential;
  String removedLogin = 'ended';
  final List<JsonObject> extraLogins = <JsonObject>[];
  final List<JsonObject> containerLogins = <JsonObject>[];
  final List<JsonObject> leftLogins = <JsonObject>[];
  JsonObject? login;
  final List<String> receivedCommands = <String>[];
  final List<String> typedKeys = <String>[];

  String answer(String inputJson) {
    final JsonObject command = decodeObject(jsonDecode(inputJson));
    final String name = decodeText(command['command']);
    receivedCommands.add(name);
    return switch (name) {
      'agent_login_status' => encodeSuccessReply(<String, Object?>{
        'claude_login': claudeLogin,
        'codex_login': codexLogin,
        'gemini_login': geminiLogin,
        'container_credential': containerCredential,
        'container_logins': _listContainerLogins(),
        'extra_logins': extraLogins,
        'left_logins': leftLogins,
      }),
      'start_agent_login' => _startLogin(
        decodeText(command['agent']),
        decodeText(command['place']),
        command['subscription'],
      ),
      'remove_agent_subscription' => _removeSubscription(
        decodeText(command['agent']),
        command['subscription'] as int?,
        decodeText(command['place']),
      ),
      'read_agent_login' => encodeSuccessReply(login),
      'type_agent_login' => _typeKeys(decodeText(command['keys'])),
      'stop_agent_login' => _stopLogin(),
      'save_agent_api_key' => _saveApiKey(decodeText(command['api_key'])),
      _ => encodeErrorReply('unknown command: $name'),
    };
  }

  void finishLogin({required String? problem}) {
    final JsonObject? running = login;
    if (running == null || running['state'] != _runningState) {
      throw StateError('no login is running');
    }
    final bool isConnected = problem == null;
    login = <String, Object?>{
      ...running,
      'state': isConnected ? 'finished' : 'failed',
      'problem': problem,
    };
    if (!isConnected) {
      return;
    }
    if (running['place'] == _containerPlace) {
      _keepContainerLogin(running['agent'], running['subscription']);
      return;
    }
    _setLogin(running['agent'], 'logged_in');
  }

  void _setLogin(Object? agent, String state) {
    switch (agent) {
      case 'codex':
        codexLogin = state;
      case 'gemini_cli':
        geminiLogin = state;
      default:
        claudeLogin = state;
    }
  }

  List<JsonObject> _listContainerLogins() {
    final bool hasCredential = containerCredential != null;
    return <JsonObject>[
      _describeContainerLogin(
        _claudeKind,
        hasCredential ? 'logged_in' : 'not_logged_in',
      ),
      if (!containerLogins.any((JsonObject kept) => _isLogin(kept, 'codex')))
        _describeContainerLogin('codex', 'not_logged_in'),
      ...containerLogins,
    ];
  }

  void _keepContainerLogin(Object? agent, Object? subscription) {
    if (agent == _claudeKind && subscription == null) {
      containerCredential = 'long_lived_token';
      return;
    }
    containerLogins.add(
      _describeContainerLogin(agent, 'logged_in', subscription),
    );
  }

  JsonObject _describeContainerLogin(
    Object? agent,
    String state, [
    Object? subscription,
  ]) {
    return <String, Object?>{
      'agent': agent,
      'subscription': ?subscription,
      'place': _containerPlace,
      'state': state,
    };
  }

  bool _isLogin(JsonObject login, String agent, [int? subscription]) {
    return login['agent'] == agent && login['subscription'] == subscription;
  }

  String _removeContainerLogin(String agent, int? subscription) {
    if (agent == _claudeKind && subscription == null) {
      containerCredential = null;
    }
    containerLogins.removeWhere(
      (JsonObject kept) => _isLogin(kept, agent, subscription),
    );
    return encodeSuccessReply('may_stay_valid');
  }

  String _removeSubscription(String agent, int? subscription, String place) {
    if (place == _containerPlace) {
      return _removeContainerLogin(agent, subscription);
    }
    leftLogins.removeWhere(
      (JsonObject left) => _isLogin(left, agent, subscription),
    );
    if (subscription == null) {
      _setLogin(agent, 'not_logged_in');
      return encodeSuccessReply('ended');
    }
    extraLogins.removeWhere(
      (JsonObject extra) => _isLogin(extra, agent, subscription),
    );
    return encodeSuccessReply(removedLogin);
  }

  String _startLogin(String agent, String place, Object? subscription) {
    if (login?['state'] == _runningState) {
      return encodeErrorReply(openLoginProblem);
    }
    final String? loginCommand = _loginCommands['$agent $place'];
    if (loginCommand == null) {
      return encodeErrorReply('$agent can log in only on this computer');
    }
    login = <String, Object?>{
      'agent': agent,
      'subscription': ?subscription,
      'place': place,
      'command': loginCommand,
      'lines': <Object?>[loginPrompt],
      'state': _runningState,
      'problem': null,
    };
    return encodeSuccessReply(null);
  }

  String _typeKeys(String keys) {
    if (login?['state'] != _runningState) {
      return encodeErrorReply('no login is open');
    }
    typedKeys.add(keys);
    return encodeSuccessReply(null);
  }

  String _stopLogin() {
    login = null;
    return encodeSuccessReply(null);
  }

  String _saveApiKey(String apiKey) {
    final String trimmed = apiKey.replaceAll(_surroundingWhitespace, '');
    if (trimmed.isEmpty) {
      return encodeErrorReply(_blankKeyProblem);
    }
    if (_breakingCharacters.hasMatch(trimmed)) {
      return encodeErrorReply(_brokenKeyProblem);
    }
    return _keepCredential('api_key');
  }

  String _keepCredential(String? credential) {
    containerCredential = credential;
    return encodeSuccessReply(null);
  }
}
