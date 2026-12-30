import 'package:agent_orchestration/shared/data/agon_placement_store.dart';
import 'package:agent_orchestration/shared/data/models/agon_placement.dart';
import 'package:shared_preferences/shared_preferences.dart';

const String _placementKey = 'agon_placement';

final class SharedPreferencesAgonPlacementStore implements AgonPlacementStore {
  const SharedPreferencesAgonPlacementStore();

  @override
  Future<AgonPlacement?> readPlacement() async {
    final SharedPreferences preferences =
        await SharedPreferences.getInstance();
    final String? storedName = preferences.getString(_placementKey);
    if (storedName == null) {
      return null;
    }
    return AgonPlacement.decode(storedName);
  }

  @override
  Future<void> savePlacement(AgonPlacement placement) async {
    final SharedPreferences preferences =
        await SharedPreferences.getInstance();
    await preferences.setString(_placementKey, placement.wireName);
  }
}
