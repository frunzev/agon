import 'package:agent_orchestration/data/models/agon_placement.dart';

abstract interface class AgonPlacementStore {
  Future<AgonPlacement?> readPlacement();

  Future<void> savePlacement(AgonPlacement placement);
}
