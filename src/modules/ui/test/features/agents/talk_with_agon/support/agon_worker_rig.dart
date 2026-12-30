import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_worker.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/fakes.dart';
import '../../../../support/scripted_agon.dart';
import 'agon_command_runs.dart';

const SectionRoute agonRigStart = SectionRoute(AppSection.approvals);

final class AgonWorkerRig {
  AgonWorkerRig({Object? lookedUp})
    : agon = ScriptedAgon(lookedUp: lookedUp),
      navigation = AppNavigation(initialRoute: agonRigStart);

  final ScriptedAgon agon;
  final AppNavigation navigation;
  final List<RunId> askedRunIds = <RunId>[];
  late final AppDependencies dependencies = agon.joinTo(
    buildGalleryDependencies(),
  );
  late final AgonWorker worker = AgonWorker(
    dependencies: dependencies,
    navigation: navigation,
    stage: dependencies.agonStage,
    onTaskAgentAsked: (Task _, RunId runId, int _) => askedRunIds.add(runId),
  );

  Future<AgonResult> carryOut(
    WidgetTester tester,
    String commandName,
    JsonObject arguments,
  ) {
    return finishWhilePumping(
      tester,
      worker.carryOut(
        AgonAction(name: commandName, arguments: arguments),
        AgonPermission.everything,
      ),
    );
  }
}
