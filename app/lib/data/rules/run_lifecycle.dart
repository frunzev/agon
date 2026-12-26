import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/rules/run_step_progress.dart';

bool isRunActive(Run run) => !isRunFinished(run.status);
