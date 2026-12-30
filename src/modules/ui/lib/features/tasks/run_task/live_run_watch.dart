import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:flutter/widgets.dart';

class LiveRunWatch extends StatefulWidget {
  const LiveRunWatch({
    required this.runId,
    required this.taskRepository,
    required this.child,
    super.key,
  });

  final RunId runId;
  final TaskRepository taskRepository;
  final Widget child;

  @override
  State<LiveRunWatch> createState() => _LiveRunWatchState();
}

class _LiveRunWatchState extends State<LiveRunWatch> {
  @override
  void initState() {
    super.initState();
    widget.taskRepository.watchRun(widget.runId);
  }

  @override
  void didUpdateWidget(LiveRunWatch oldWidget) {
    super.didUpdateWidget(oldWidget);
    final bool watchesTheSameRun =
        oldWidget.runId == widget.runId &&
        oldWidget.taskRepository == widget.taskRepository;
    if (watchesTheSameRun) {
      return;
    }
    oldWidget.taskRepository.stopWatchingRun(oldWidget.runId);
    widget.taskRepository.watchRun(widget.runId);
  }

  @override
  void dispose() {
    widget.taskRepository.stopWatchingRun(widget.runId);
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => widget.child;
}
