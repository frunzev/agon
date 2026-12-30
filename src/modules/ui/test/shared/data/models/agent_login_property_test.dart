import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/hostile_texts.dart';
import '../../bridge/support/list_copy_properties.dart';
import 'support/domain_model_properties.dart';

const List<AgentCredentialKind?> _possibleCredentials = <AgentCredentialKind?>[
  null,
  ...AgentCredentialKind.values,
];

LoginTerminal _buildLoginTerminal(ModelFieldValues fieldValues) {
  return LoginTerminal(
    agent: AgentKind.claudeCode,
    place: fieldValues[0]! as AgentPlace,
    command: fieldValues[1]! as String,
    lines: fieldValues[2]! as List<String>,
    state: fieldValues[3]! as LoginTerminalState,
    problem: fieldValues[4] as String?,
  );
}

ModelFieldValues _randomLoginTerminalFields(Random random) {
  return <Object?>[
    pickOne(random, AgentPlace.values),
    randomHostileText(random),
    randomHostileTexts(random),
    pickOne(random, LoginTerminalState.values),
    if (random.nextBool()) null else randomHostileText(random),
  ];
}

ModelFieldValues _readLoginTerminalFields(LoginTerminal terminal) {
  return <Object?>[
    terminal.place,
    terminal.command,
    terminal.lines,
    terminal.state,
    terminal.problem,
  ];
}

void main() {
  testModelConstructorProperties(
    ModelConstructor<AgentLoginStatus>(
      testNamePrefix: 'test_agent_login_status_constructor_property',
      seed: 690101,
      randomFieldValues: (Random random) => <Object?>[
        pickOne(random, AgentLoginState.values),
        pickOne(random, _possibleCredentials),
      ],
      construct: (ModelFieldValues fieldValues) => AgentLoginStatus(
        claudeLogin: fieldValues[0]! as AgentLoginState,
        containerCredential: fieldValues[1] as AgentCredentialKind?,
      ),
      readFieldValues: (AgentLoginStatus status) => <Object?>[
        status.claudeLogin,
        status.containerCredential,
      ],
    ),
  );

  testModelConstructorProperties(
    const ModelConstructor<LoginTerminal>(
      testNamePrefix: 'test_login_terminal_constructor_property',
      seed: 690111,
      randomFieldValues: _randomLoginTerminalFields,
      construct: _buildLoginTerminal,
      readFieldValues: _readLoginTerminalFields,
    ),
  );

  testListCopyProperties(
    ListCopy<LoginTerminal, String>(
      testNamePrefix: 'test_login_terminal_constructor_property_lines',
      seed: 690121,
      buildElement: randomHostileText,
      construct: (Random random, List<String> lines) => LoginTerminal(
        agent: AgentKind.claudeCode,
        place: pickOne(random, AgentPlace.values),
        command: randomHostileText(random),
        lines: lines,
        state: pickOne(random, LoginTerminalState.values),
        problem: null,
      ),
      readList: (LoginTerminal terminal) => terminal.lines,
    ),
  );
}
