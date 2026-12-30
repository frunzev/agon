import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_worker.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/desktop_step_arguments.dart';
import '../support/scripted_agon.dart';
import 'agon_on_the_desktop_ui_world.dart';

const JsonObject lookAtScreen = <String, Object?>{'command': 'look_at_screen'};
const String _request = 'please do this';

AgonWorker buildAgonWorker(AgonOnTheDesktopWorld world) {
  return AgonWorker(
    dependencies: world.windows.dependencies,
    navigation: world.windows.navigation,
    stage: world.windows.dependencies.agonStage,
    onTaskAgentAsked: (Task _, RunId _, int _) {},
  );
}

Future<AgonResult> carryOutAsAgon(
  AgonOnTheDesktopWorld world,
  JsonObject command,
) {
  return buildAgonWorker(world).carryOut(
    AgonAction(name: command['command']! as String, arguments: command),
    AgonPermission.everything,
  );
}

void prepareAgonAnswer(
  AgonOnTheDesktopWorld world,
  List<JsonObject> commands,
) {
  world.windows.agon.answerNext(writeAgonReply('Doing it now.', commands));
}

Future<void> letAgonDoFromPopup(
  AgonOnTheDesktopWorld world,
  DesktopStep step,
) async {
  world.prepareAgon(writeStepAsAgon(step));
  await world.writeInPopup(_request);
}

Future<void> letAgonTryFromFullApp(
  AgonOnTheDesktopWorld world,
  JsonObject command,
) async {
  world.prepareAgon(command);
  await world.windows.writeIn(world.windows.mainWindow, _request);
}

List<AgonResult> listResultsToldToAgon(AgonOnTheDesktopWorld world) {
  final List<AgonResult> results = <AgonResult>[];
  for (final String message in world.windows.agon.receivedMessages) {
    final AgonNote? note = readAgonNote(message);
    if (note is AgonResultsNote) {
      results.addAll(note.results);
    }
  }
  return results;
}

int countPicturesSentToAgon(AgonOnTheDesktopWorld world) {
  int count = 0;
  for (final String message in world.windows.agon.receivedMessages) {
    count += readAttachedFiles(message).files.length;
  }
  return count;
}

Future<void> tapInPopup(AgonOnTheDesktopWorld world, String label) async {
  await world.tester.tap(
    find.descendant(of: world.windows.popup, matching: find.text(label)),
  );
  await world.windows.settle();
}
