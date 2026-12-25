import 'package:shared_preferences/shared_preferences.dart';

import 'package:agent_orchestration/data/appearance_store.dart';
import 'package:agent_orchestration/data/models/appearance.dart';

const String _appearanceKey = 'appearance';

final class SharedPreferencesAppearanceStore implements AppearanceStore {
  const SharedPreferencesAppearanceStore();

  @override
  Future<Appearance?> readAppearance() async {
    final SharedPreferences preferences =
        await SharedPreferences.getInstance();
    final String? storedName = preferences.getString(_appearanceKey);
    if (storedName == null) {
      return null;
    }
    return Appearance.decode(storedName);
  }

  @override
  Future<void> saveAppearance(Appearance appearance) async {
    final SharedPreferences preferences =
        await SharedPreferences.getInstance();
    await preferences.setString(_appearanceKey, appearance.wireName);
  }
}
