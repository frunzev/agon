import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/desktop/desktop_gate.dart';
import 'package:agent_orchestration/shared/desktop/desktop_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../shared/desktop/support/pretend_computer.dart';
import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/memory_secret_store.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'sandbox_switch_ui_steps.dart';

const Map<String, JsonObject> _computerUses = <String, JsonObject>{
  'look at the screen': <String, Object?>{'command': 'look_at_screen'},
  'open an application': <String, Object?>{
    'command': 'open_application',
    'purpose': 'ordinary',
    'name': 'Notes',
  },
  'move the pointer': <String, Object?>{
    'command': 'move_pointer',
    'purpose': 'ordinary',
    'x': 10,
    'y': 20,
  },
  'click': <String, Object?>{
    'command': 'click',
    'purpose': 'ordinary',
    'x': 10,
    'y': 20,
  },
  'scroll': <String, Object?>{
    'command': 'scroll',
    'purpose': 'ordinary',
    'x': 10,
    'y': 20,
    'lines': 3,
  },
  'type text': <String, Object?>{
    'command': 'type_text',
    'purpose': 'ordinary',
    'text': 'made-up text',
  },
  'press keys': <String, Object?>{
    'command': 'press_keys',
    'purpose': 'ordinary',
    'keys': <String>['enter'],
  },
  'check a folder': <String, Object?>{
    'command': 'check_local_folder',
    'path': '/made-up',
  },
  'create a folder': <String, Object?>{
    'command': 'create_local_folder',
    'parent': '/made-up',
    'name': 'site',
  },
};
const JsonObject _turnSandboxOff = <String, Object?>{
  'command': 'choose_agent_offers',
  'offers': <String>['container', 'local_process'],
  'accepts_danger': true,
};

List<MainAgentUiStep> listMainAgentKeptAwaySteps() {
  final Expando<PretendComputer> computers = Expando<PretendComputer>();
  return <MainAgentUiStep>[
    sandboxOnStep,
    sandboxStaysOnStep,
    sandboxOffStep,
    const MainAgentUiStep(
      pattern: 'Agon asks to turn the sandbox off',
      handler: _askToTurnOff,
    ),
    const MainAgentUiStep(
      pattern: 'the app does not know this command',
      handler: _checkUnknownCommand,
    ),
    for (final MapEntry<String, JsonObject> use in _computerUses.entries)
      MainAgentUiStep(
        pattern: 'Agon asks to ${use.key}',
        handler:
            (
              MainAgentUiWorld world,
              StepCaptures captures,
              DataTable table,
            ) async {
              computers[world] = await _allowComputerUse(world);
              await world.letAgonAct(use.value);
            },
      ),
    const MainAgentUiStep(
      pattern: 'the app refuses it because the sandbox is on',
      handler: _checkRefused,
    ),
    MainAgentUiStep(
      pattern: 'nothing on this computer was looked at or used',
      handler:
          (
            MainAgentUiWorld world,
            StepCaptures captures,
            DataTable table,
          ) async {
            expect(computers[world]!.isUntouched, isTrue);
            final FakeDeviceRepository devices =
                world.dependencies.deviceRepository as FakeDeviceRepository;
            expect(devices.localFolderUses, 0);
          },
    ),
  ];
}

Future<PretendComputer> _allowComputerUse(MainAgentUiWorld world) async {
  final DesktopControl control = await DesktopControl.load(
    MemorySecretStore(),
  );
  await control.allow();
  final PretendComputer computer = PretendComputer();
  world.replaceDependencies(
    replaceRepositories(
      world.dependencies,
      desktopGate: DesktopGate(computer: computer, control: control),
    ),
  );
  return computer;
}

Future<void> _askToTurnOff(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.letAgonAct(_turnSandboxOff);

Future<void> _checkUnknownCommand(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.readLastResult().problem, contains('There is no command'));
}

Future<void> _checkRefused(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.readLastResult().problem, sandboxOnProblem);
}
