import 'package:agent_orchestration/shared/data/models/agon_placement.dart';

abstract interface class AgonPlacementStore {
  Future<AgonPlacement?> readPlacement();

  Future<void> savePlacement(AgonPlacement placement);
}
