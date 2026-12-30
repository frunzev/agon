import 'dart:math';

import 'package:agent_orchestration/shared/background/runner_presence.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/agon_progress_store.dart';
import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';

import '../../../../support/fakes.dart';
import '../../../../support/fixed_clock.dart';
import '../../../../support/fixed_qr_code_scanner.dart';
import '../../../../support/memory_workspace_choice_store.dart';
import '../../../../support/random_inputs.dart';
import '../../../../support/recording_runner_presence.dart';

typedef DependencyCollaborators = ({
  Clock clock,
  FixedQrCodeScanner qrCodeScanner,
  RunnerPresence? runnerPresence,
});

DependencyCollaborators randomDependencyCollaborators(Random random) {
  final RunnerPresence? runnerPresence = random.nextBool()
      ? RecordedRunnerPresence(isStartAtLoginChosen: random.nextBool())
            .presence
      : null;
  return (
    clock: FixedClock(randomUtcMoment(random)),
    qrCodeScanner: FixedQrCodeScanner(null),
    runnerPresence: runnerPresence,
  );
}

NodeDependencies buildDependenciesWith(
  NodeCommandChannel channel,
  DependencyCollaborators collaborators, {
  AgonProgressStore? agonProgressStore,
}) {
  return buildNodeDependencies(
    agonPlacementStore: FakeAgonPlacementStore(),
    agonProgressStore: agonProgressStore ?? FakeAgonProgressStore(),
    agentChoiceStore: FakeAgentChoiceStore(),
    channel: channel,
    clock: collaborators.clock,
    qrCodeScanner: collaborators.qrCodeScanner,
    workspaceChoiceStore: MemoryWorkspaceChoiceStore(chosenWorkspaceId: null),
    runnerPresence: collaborators.runnerPresence,
    appearanceSetting: AppearanceSetting(FakeAppearanceStore()),
    systemNotifications: null,
    desktopGate: null,
    voice: null,
  );
}
