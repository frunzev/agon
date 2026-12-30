import 'package:agent_orchestration/features/agents/talk_with_agon/desktop_question_card.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question.dart';
import 'package:agent_orchestration/shared/desktop/desktop_refusal.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:flutter_test/flutter_test.dart';

import '../shared/desktop/support/random_desktop_steps.dart';
import 'agon_on_the_desktop_actions.dart';
import 'agon_on_the_desktop_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';

const Duration _longWait = Duration(days: 1);

typedef _Button = ({String application, String label, StepPurpose purpose});

const Map<String, _Button> _sensitiveButtons = <String, _Button>{
  'pay for something': (
    application: 'Chrome',
    label: 'Pay now',
    purpose: StepPurpose.pay,
  ),
  'send a message to somebody': (
    application: 'Slack',
    label: 'Send',
    purpose: StepPurpose.send,
  ),
  'log in to an account': (
    application: 'Chrome',
    label: 'Log in',
    purpose: StepPurpose.logIn,
  ),
  'change a setting of the computer': (
    application: 'System Settings',
    label: 'Dark mode',
    purpose: StepPurpose.changeSetting,
  ),
};
const _Button _sendEmail = (
  application: 'Mail',
  label: 'Send',
  purpose: StepPurpose.send,
);
const List<String> _wishesToSend = <String>[
  'Agon waits to send an email',
  'Agon waits to send an email with the mouse',
];

List<AgonOnTheDesktopStep> listDesktopDecisionSteps() {
  return <AgonOnTheDesktopStep>[
    for (final MapEntry<String, _Button> button in _sensitiveButtons.entries)
      AgonOnTheDesktopStep(
        pattern: 'Agon is about to ${button.key}',
        handler: _ButtonPress(button.value).pressAsAgon,
      ),
    const AgonOnTheDesktopStep(
      pattern: 'Agon is about to delete a file',
      handler: _deleteFileAsAgon,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'Agon waits until the user decides',
      handler: _checkWaitsForUser,
    ),
    for (final String wish in _wishesToSend)
      AgonOnTheDesktopStep(
        pattern: wish,
        handler: const _ButtonPress(_sendEmail).pressAsAgon,
      ),
    const AgonOnTheDesktopStep(
      pattern: 'Agon waits to send an email with the keyboard',
      handler: _sendWithKeysAsAgon,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the app with the email does not come back to the front',
      handler: _keepEmailAway,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the user approves it',
      handler: _approve,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the popup chat is out of the way',
      handler: _checkPopupGone,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the email is sent once',
      handler: _checkSentOnce,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'Agon is told that the app did not come back',
      handler: _checkToldNotBack,
    ),
    const AgonOnTheDesktopStep(pattern: 'the user denies it', handler: _deny),
    const AgonOnTheDesktopStep(
      pattern: 'the email is not sent',
      handler: _checkNothingDone,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'Agon is told that the user denied it',
      handler: _checkToldDenied,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the workspace {string} is set to never ask',
      handler: _setNeverAsk,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'Agon still asks the user first',
      handler: _checkWaitsForUser,
    ),
  ];
}

final class _ButtonPress {
  const _ButtonPress(this.button);

  final _Button button;

  Future<void> pressAsAgon(
    AgonOnTheDesktopWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    await world.openPopup();
    world.showButton(application: button.application, label: button.label);
    await letAgonDoFromPopup(
      world,
      Click(point: buttonPlace, purpose: button.purpose),
    );
  }
}

Future<void> _deleteFileAsAgon(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openPopup();
  world.rig.computer.focusedElement = buildElement(
    application: 'Finder',
    label: 'notes.txt',
  );
  await letAgonDoFromPopup(
    world,
    PressKeys(
      keys: const <String>['command', 'backspace'],
      purpose: StepPurpose.delete,
    ),
  );
}

Future<void> _checkWaitsForUser(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final DesktopQuestion? question = world.rig.control.openQuestion;
  expect(question, isNotNull);
  await world.tester.pump(_longWait);
  expect(world.rig.control.openQuestion, same(question));
  expect(world.rig.computer.isUntouched, isTrue);

  await tapInPopup(world, approveStepLabel);
  expect(world.rig.control.openQuestion, isNull);
  expect(world.rig.computer.isUntouched, isFalse);
  expect(listResultsToldToAgon(world).single.problem, isNull);
}

Future<void> _sendWithKeysAsAgon(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openPopup();
  world.rig.computer.focusedElement = buildElement(
    application: _sendEmail.application,
    label: 'Message',
  );
  await letAgonDoFromPopup(
    world,
    PressKeys(
      keys: const <String>['command', 'enter'],
      purpose: _sendEmail.purpose,
    ),
  );
}

Future<void> _keepEmailAway(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.rig.computer.timeUntilReturn = null;
}

Future<void> _approve(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapInPopup(world, approveStepLabel);
  await world.tester.pump(_longWait);
  await world.windows.settle();
}

Future<void> _checkPopupGone(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.windows.popup, findsNothing);
}

Future<void> _checkSentOnce(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.rig.computer.stepCount, 1);
  expect(world.rig.computer.touchedApplications, <String>{
    _sendEmail.application,
  });
  expect(listResultsToldToAgon(world).single.problem, isNull);
}

Future<void> _checkToldNotBack(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    listResultsToldToAgon(world).single.problem,
    applicationNotBackProblem,
  );
}

Future<void> _deny(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapInPopup(world, denyStepLabel);
}

Future<void> _checkNothingDone(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.rig.control.openQuestion, isNull);
  expect(world.rig.computer.isUntouched, isTrue);
}

Future<void> _checkToldDenied(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(listResultsToldToAgon(world).single.problem, deniedProblem);
}

Future<void> _setNeverAsk(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAllowed();
  final WorkspaceRepository workspaces =
      world.windows.dependencies.workspaceRepository;
  final Workspace workspace = workspaces.listWorkspaces().singleWhere(
    (Workspace listed) => listed.name == captures.texts.single,
  );
  await workspaces.changeApprovalPolicy(
    workspaceId: workspace.id,
    approvalPolicy: ApprovalPolicy.neverAsk,
  );
}
