import 'package:agent_orchestration/shared/data/agon_placement_store.dart';
import 'package:agent_orchestration/shared/data/models/agon_placement.dart';

final class FakeAgonPlacementStore implements AgonPlacementStore {
  AgonPlacement? _placement;

  @override
  Future<AgonPlacement?> readPlacement() async => _placement;

  @override
  Future<void> savePlacement(AgonPlacement placement) async {
    _placement = placement;
  }
}
