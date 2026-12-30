import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/person_step_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/person_step_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:agent_orchestration/shared/data/repository/person_step_repository.dart';
import 'package:agent_orchestration/shared/data/rules/person_answers.dart';
import 'package:flutter/foundation.dart';

final class NodeBackedPersonStepRepository extends ChangeNotifier
    implements PersonStepRepository, NodeSynchronized {
  NodeBackedPersonStepRepository({required NodeCommandChannel channel})
    : _channel = channel;

  final NodeCommandChannel _channel;
  final FetchSequence _fetches = FetchSequence();
  List<OpenPersonStep> _openSteps = const <OpenPersonStep>[];

  @override
  List<OpenPersonStep> listOpenPersonSteps() => _openSteps;

  @override
  Future<void> load() async {
    final int fetch = _fetches.startFetch();
    final List<node.OpenPersonStep> openSteps = await executeNodeCommand(
      _channel,
      const ListPersonStepsCommand(),
    );
    if (!_fetches.acceptIfNewest(fetch)) {
      return;
    }

    _openSteps = List<OpenPersonStep>.unmodifiable(<OpenPersonStep>[
      for (final node.OpenPersonStep openStep in openSteps)
        mapOpenPersonStepFromNode(openStep),
    ]);
    notifyListeners();
  }

  @override
  Future<void> applyChange(node.ChangeTopic topic) async {
    switch (topic) {
      case node.RunChanged():
      case node.AreaChanged(area: node.ChangeArea.tasks):
      case node.AreaChanged(area: node.ChangeArea.workspaces):
        await load();
      case node.AreaChanged():
        return;
    }
  }

  @override
  Future<void> answerPersonStep({
    required RunId runId,
    required String stepName,
    required String answer,
  }) async {
    refuseBlankAnswer(answer);
    await executeNodeCommand(
      _channel,
      AnswerPersonStepCommand(
        runId: runId,
        stepName: stepName,
        answer: answer,
      ),
    );
    await load();
  }
}
