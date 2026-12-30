import 'package:agent_orchestration/shared/data/models/agon_progress.dart';

abstract interface class AgonProgressStore {
  Future<AgonProgress?> readProgress();

  Future<bool> saveProgress(AgonProgress progress);
}
