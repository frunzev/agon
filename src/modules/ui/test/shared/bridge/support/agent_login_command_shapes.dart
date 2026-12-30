import 'dart:math';

import 'package:agent_orchestration/shared/bridge/commands/agent_login_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart'
    show RemovedLogin;
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';

import '../../../support/random_inputs.dart';
import 'command_shape.dart';
import 'node_json_primitives.dart';
import 'node_wire_names.dart';
import 'random_agent_choice_json.dart';

const List<String> _credentialWireNames = <String>[
  'long_lived_token',
  'api_key',
];
const List<String> _loginStateWireNames = <String>[
  'running',
  'finished',
  'failed',
];
const List<String> _loginCommandTexts = <String>[
  'claude auth login',
  'claude setup-token',
  'codex login',
  'gemini',
];

const List<CommandShape> agentLoginCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'agent_login_status',
    argumentFields: <String>{},
    buildCommand: _buildStatus,
    buildReplyJson: randomAgentLoginStatusJson,
    encodeReply: encodeValueReply,
  ),
  CommandShape(
    commandName: 'start_agent_login',
    argumentFields: <String>{'agent', 'place'},
    buildCommand: _buildStart,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
  CommandShape(
    commandName: 'read_agent_login',
    argumentFields: <String>{},
    buildCommand: _buildRead,
    buildReplyJson: randomOptionalAgentLoginJson,
    encodeReply: _encodeOptionalValueReply,
  ),
  CommandShape(
    commandName: 'type_agent_login',
    argumentFields: <String>{'keys'},
    buildCommand: _buildType,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
  CommandShape(
    commandName: 'stop_agent_login',
    argumentFields: <String>{},
    buildCommand: _buildStop,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
  CommandShape(
    commandName: 'save_agent_api_key',
    argumentFields: <String>{'api_key'},
    buildCommand: _buildSaveApiKey,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
  CommandShape(
    commandName: 'remove_agent_subscription',
    argumentFields: <String>{'agent', 'subscription'},
    buildCommand: _buildRemoval,
    buildReplyJson: _buildRemovedLogin,
    encodeReply: _encodeRemovedLogin,
  ),
  CommandShape(
    commandName: 'forget_agent_credential',
    argumentFields: <String>{},
    buildCommand: _buildForget,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
];

Object? randomAgentLoginStatusJson(Random random) {
  return <String, Object?>{
    'claude_login': pickOne(random, nodeAgentLoginStates),
    'codex_login': pickOne(random, nodeAgentLoginStates),
    'gemini_login': pickOne(random, nodeAgentLoginStates),
    'container_credential': random.nextBool()
        ? null
        : pickOne(random, _credentialWireNames),
    'extra_logins': randomListOf(random, randomRunnerAgentJson),
  };
}

Object? randomAgentLoginJson(Random random) {
  final String state = pickOne(random, _loginStateWireNames);
  return <String, Object?>{
    'agent': pickOne(random, nodeAgentKinds),
    'place': pickOne(random, AgentPlace.values).wireName,
    'command': pickOne(random, _loginCommandTexts),
    'lines': randomTexts(random),
    'state': state,
    'problem': state == 'failed' ? randomText(random) : null,
  };
}

Object? randomOptionalAgentLoginJson(Random random) {
  if (random.nextBool()) {
    return null;
  }
  return randomAgentLoginJson(random);
}

Object? _encodeOptionalValueReply(Object? decodedReply) {
  if (decodedReply == null) {
    return null;
  }
  return encodeValueReply(decodedReply);
}

NodeCommand<Object?> _buildStatus(Random random) {
  return const AgentLoginStatusCommand();
}

NodeCommand<Object?> _buildStart(Random random) {
  return StartAgentLoginCommand(
    agent: pickOne(random, AgentKind.values),
    place: pickOne(random, AgentPlace.values),
  );
}

Object? _buildRemovedLogin(Random random) {
  return pickOne(random, RemovedLogin.values).wireName;
}

Object? _encodeRemovedLogin(Object? decodedReply) {
  return (decodedReply! as RemovedLogin).wireName;
}

NodeCommand<Object?> _buildRemoval(Random random) {
  return RemoveAgentSubscriptionCommand(
    subscription: AgentSubscription(
      pickOne(random, AgentKind.values),
      2 + random.nextInt(9),
    ),
  );
}

NodeCommand<Object?> _buildRead(Random random) {
  return const ReadAgentLoginCommand();
}

NodeCommand<Object?> _buildType(Random random) {
  return TypeAgentLoginCommand(keys: randomText(random));
}

NodeCommand<Object?> _buildStop(Random random) {
  return const StopAgentLoginCommand();
}

NodeCommand<Object?> _buildSaveApiKey(Random random) {
  return SaveAgentApiKeyCommand(apiKey: randomText(random));
}

NodeCommand<Object?> _buildForget(Random random) {
  return const ForgetAgentCredentialCommand();
}
