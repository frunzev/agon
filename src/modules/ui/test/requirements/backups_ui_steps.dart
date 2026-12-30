import 'package:agent_orchestration/features/devices/keep_backup/machine_backup_switch.dart';
import 'package:agent_orchestration/features/devices/keep_backup/server_group_text.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/widgets/periodic_refresh.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/screens/app_server_section_harness.dart';
import 'backups_old_copy_steps.dart';
import 'backups_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';

typedef BackupsUiStep = StepDefinition<BackupsUiWorld>;

const int _firstBackupLag = 3;
const int _secondBackupLag = 12;

const List<BackupsUiStep> backupsSteps = <BackupsUiStep>[
  ...backupsOldCopySteps,
  BackupsUiStep(
    pattern: '{string} and {string} keep backups of the app server',
    handler: _keepTwoBackups,
  ),
  BackupsUiStep(
    pattern: 'the user opens the app server settings',
    handler: _openSettings,
  ),
  BackupsUiStep(
    pattern: 'the settings list {string} and {string} as backups',
    handler: _checkListedAsBackups,
  ),
  BackupsUiStep(
    pattern: 'each backup shows how many changes it is behind',
    handler: _checkEachLag,
  ),
  BackupsUiStep(
    pattern: 'the clients {string} and {string} and the runner {string}',
    handler: _pairMachines,
  ),
  BackupsUiStep(
    pattern: '{string} and {string} each have a backup switch',
    handler: _checkHaveSwitch,
  ),
  BackupsUiStep(
    pattern: '{string} has no backup switch',
    handler: _checkHasNoSwitch,
  ),
  BackupsUiStep(
    pattern: '{string} hosts the app server',
    handler: _hostServer,
  ),
  BackupsUiStep(
    pattern: '{string} keeps a backup of the app server',
    handler: _keepFreshBackup,
  ),
  BackupsUiStep(
    pattern: 'the user opens the app server settings on {string}',
    handler: _openSettingsOn,
  ),
  BackupsUiStep(
    pattern: '{string} shows only {string}',
    handler: _checkShowsOnly,
  ),
  BackupsUiStep(
    pattern: '{string} keeps a backup that is {int} changes behind',
    handler: _keepLateBackup,
  ),
  BackupsUiStep(
    pattern: 'the user opened the app server settings',
    handler: _openSettings,
  ),
  BackupsUiStep(
    pattern: 'the backup on {string} catches up',
    handler: _catchUp,
  ),
  BackupsUiStep(
    pattern: '{string} soon shows {string}',
    handler: _checkSoonShows,
  ),
  BackupsUiStep(pattern: '{string} shows {string}', handler: _checkShows),
  BackupsUiStep(
    pattern: 'the switch of {string} turns its backup off',
    handler: _checkSwitchTurnsOff,
  ),
];

Future<void> _keepTwoBackups(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String first, String second] = captures.texts;
  world.keepBackup(first, changesBehind: _firstBackupLag);
  world.keepBackup(second, changesBehind: _secondBackupLag);
}

Future<void> _openSettings(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.openServerSettings(thisMachine: usualServerHost);

Future<void> _checkListedAsBackups(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String name in captures.texts) {
    expect(
      world.listMachineTexts(name).single,
      startsWith(describeServerBackup('')),
    );
  }
}

Future<void> _checkEachLag(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<String> backupNames = <String>[
    for (final MachineBackupSwitch machine
        in world.tester.widgetList<MachineBackupSwitch>(
          find.byType(MachineBackupSwitch),
        ))
      if (machine.isOn) machine.deviceName,
  ];

  expect(backupNames, hasLength(2));
  for (final String name in backupNames) {
    final int changesBehind = world.countChangesBehind(name);
    expect(
      world.listMachineTexts(name).single,
      contains('$changesBehind changes behind'),
    );
  }
}

Future<void> _pairMachines(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String firstClient, String secondClient, String runner] =
      captures.texts;
  world.addMachine(firstClient, DeviceRole.client);
  world.addMachine(secondClient, DeviceRole.client);
  world.addMachine(runner, DeviceRole.runner);
}

Future<void> _checkHaveSwitch(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String name in captures.texts) {
    expect(findBackupSwitchOf(name), findsOneWidget, reason: name);
  }
}

Future<void> _checkHasNoSwitch(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findBackupSwitchOf(captures.texts.single), findsNothing);
}

Future<void> _hostServer(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(captures.texts.single, usualServerHost);
}

Future<void> _keepFreshBackup(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.keepBackup(captures.texts.single, changesBehind: 0);
}

Future<void> _openSettingsOn(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.openServerSettings(thisMachine: captures.texts.single);

Future<void> _checkShowsOnly(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String name, String shown] = captures.texts;
  expect(world.listMachineTexts(name), <String>[shown]);
  expect(findBackupSwitchOf(name), findsNothing);
}

Future<void> _checkShows(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String name, String shown] = captures.texts;
  expect(world.listMachineTexts(name), <String>[shown]);
}

Future<void> _keepLateBackup(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.keepBackup(
    captures.texts.single,
    changesBehind: captures.numbers.single,
  );
}

Future<void> _catchUp(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.catchUp(captures.texts.single);
}

Future<void> _checkSoonShows(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String name, String shown] = captures.texts;
  expect(world.listMachineTexts(name), isNot(<String>[shown]));

  await world.tester.pump(refreshInterval);
  await world.tester.pump();

  expect(world.listMachineTexts(name), <String>[shown]);
}

Future<void> _checkSwitchTurnsOff(
  BackupsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String name = captures.texts.single;
  expect(world.keepsBackupNow(name), isTrue);

  await tapVisible(world.tester, findBackupSwitchOf(name));
  await pumpFrames(world.tester);

  expect(world.keepsBackupNow(name), isFalse);
}
