import 'package:agent_orchestration/shared/bridge/codecs/run_progress_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/run.dart';

Run mapRunViewFromNode(node.RunView view) {
  final Run run = view.run;
  return Run(
    id: run.id,
    taskId: run.taskId,
    number: run.number,
    status: run.status,
    steps: run.steps,
    log: run.log,
    chat: run.chat,
    failure: run.failure,
    link: view.link,
    linkLostAt: view.linkLostAt,
    agentSession: run.agentSession,
    worktreeBranch: run.worktreeBranch,
    startedBy: run.startedBy,
    startedAt: run.startedAt,
    finishedAt: run.finishedAt,
    notes: run.notes,
  );
}
