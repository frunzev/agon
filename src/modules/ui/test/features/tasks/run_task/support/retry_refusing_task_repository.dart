import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';

import '../../../../support/screens/forwarding_task_repository.dart';

final class RetryRefusingTaskRepository extends ForwardingTaskRepository {
  RetryRefusingTaskRepository({
    required super.stored,
    required this.refusal,
    required this.refusalArrival,
  });

  final Object refusal;
  final Future<void> refusalArrival;
  int retryAttempts = 0;

  @override
  Future<Run> retryRun(RunId runId) async {
    retryAttempts += 1;
    await refusalArrival;
    return await Future<Run>.error(refusal);
  }
}
