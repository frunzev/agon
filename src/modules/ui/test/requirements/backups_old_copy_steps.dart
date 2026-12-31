import 'package:agent_orchestration/features/main_window/startup/old_copy.dart';
import 'package:agent_orchestration/features/main_window/startup/set_up_again_button.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/features/main_window/startup/use_old_copy_dialog.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_failure.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/startup/support/failing_startup_gate.dart';
import '../features/main_window/startup/support/old_copy_answers.dart';
import '../support/app_harness.dart';
import '../support/gallery/gallery_moments.dart';
import '../support/gallery/gallery_workspaces.dart';
import 'backups_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';

const String _unreachableMessage = 'could not reach the app server';
const Duration _copyAge = Duration(hours: 3);
const List<String> _choicesWithoutCopy = <String>[
  retryStartupLabel,
  enterPairingCodeLabel,
];

const List<StepDefinition<BackupsUiWorld>> backupsOldCopySteps =
    <StepDefinition<BackupsUiWorld>>[
      StepDefinition<BackupsUiWorld>(
        pattern: '{string} has not reached the app server since it started',
        handler: _keepOldCopy,
      ),
      StepDefinition<BackupsUiWorld>(
        pattern: 'the user opens the app on {string}',
        handler: _openApp,
      ),
      StepDefinition<BackupsUiWorld>(
        pattern: 'the app says how old the copy on {string} is',
        handler: _checkAge,
      ),
      StepDefinition<BackupsUiWorld>(
        pattern: 'it asks before {string} becomes the app server',
        handler: _checkQuestion,
      ),
      StepDefinition<BackupsUiWorld>(
        pattern: '{string} keeps no copy of the app server, which is off',
        handler: _keepNoCopy,
      ),
      StepDefinition<BackupsUiWorld>(
        pattern: 'the app says that the app server does not answer',
        handler: _checkSilentServer,
      ),
      StepDefinition<BackupsUiWorld>(
        pattern: 'trying again and entering a pairing code are all it offers',
        handler: _checkOnlyChoices,
      ),
      StepDefinition<BackupsUiWorld>(
        pattern: 'the user presses {string} once the app server is back',
        handler: _pressWithServerBack,
      ),
      StepDefinition<BackupsUiWorld>(
        pattern: 'the app server answers again while the user waits',
        handler: _waitUntilServerIsBack,
      ),
      StepDefinition<BackupsUiWorld>(
        pattern: 'the app opens on {string}',
        handler: _checkAppIsOpen,
      ),
      StepDefinition<BackupsUiWorld>(
        pattern: 'the user chooses {string} and then {string}',
        handler: _chooseInOrder,
      ),
      StepDefinition<BackupsUiWorld>(
        pattern: '{string} does not become the app server',
        handler: _checkCopyIsUnused,
      ),
      StepDefinition<BackupsUiWorld>(
        pattern: 'the app still offers {string} and {string}',
        handler: _checkOffers,
      ),
    ];

Future<void> _keepOldCopy(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.oldCopy = OldCopy(
    savedAt: galleryNow.subtract(_copyAge),
    seenAt: galleryNow,
  );
}

Future<void> _keepNoCopy(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.oldCopy = null;
}

Future<void> _openApp(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await pumpGateFailingWith(
    world.tester,
    size: desktopSize,
    starts: world.appStarts,
    problem: translateNodeFailure(
      const NodeCommandFailure(
        _unreachableMessage,
        kind: serverUnreachableFailureKind,
      ),
    ),
  );
  await answerOldCopySearch(world.tester, world.appStarts, world.oldCopy);
}

Future<void> _checkAge(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final OldCopy copy = world.oldCopy!;
  final String age = describeTimeSince(copy.savedAt, copy.seenAt);
  expect(find.textContaining(age), findsOneWidget);
}

Future<void> _checkQuestion(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapStartupChoice(world.tester, useOldCopyLabel);
  expect(find.text(useOldCopyQuestion), findsOneWidget);
  expect(world.appStarts.oldCopyStarts, isEmpty);

  await confirmOldCopy(world.tester);
  expect(world.appStarts.oldCopyStarts, hasLength(1));
}

Future<void> _checkSilentServer(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(silentServerTitle), findsOneWidget);
}

Future<void> _checkOnlyChoices(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<String> offered = <String>[
    for (final AppButton choice in world.tester.widgetList<AppButton>(
      find.byType(AppButton),
    ))
      choice.label,
  ];
  expect(offered, unorderedEquals(_choicesWithoutCopy));
}

Future<void> _pressWithServerBack(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapStartupChoice(world.tester, captures.texts.single);
  await finishLatestStart(world.tester, world.appStarts);
}

Future<void> _waitUntilServerIsBack(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await answerThatServerIsBack(world.tester, world.appStarts);
  expect(world.appStarts.runningNodeStarts, hasLength(1));
  await finishLatestStart(world.tester, world.appStarts);
}

Future<void> _checkAppIsOpen(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.appStarts.appStarts, hasLength(1));
  expect(find.text(silentServerTitle), findsNothing);
  expect(find.text(galleryWorkspaces.first.name), findsWidgets);
}

Future<void> _chooseInOrder(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String label in captures.texts) {
    await tapStartupChoice(world.tester, label);
  }
}

Future<void> _checkCopyIsUnused(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.appStarts.oldCopyStarts, isEmpty);
  expect(find.text(useOldCopyQuestion), findsNothing);
}

Future<void> _checkOffers(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String label in captures.texts) {
    expect(find.text(label), findsOneWidget);
  }
}
