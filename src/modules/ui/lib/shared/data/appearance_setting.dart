import 'package:agent_orchestration/shared/data/appearance_store.dart';
import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:flutter/foundation.dart';

const Appearance defaultAppearance = Appearance.dark;

final class AppearanceSetting extends ChangeNotifier {
  AppearanceSetting(this._store, [this._appearance = defaultAppearance]);

  static Future<AppearanceSetting> load(AppearanceStore store) async {
    final Appearance? chosenEarlier = await store.readAppearance();
    return AppearanceSetting(store, chosenEarlier ?? defaultAppearance);
  }

  final AppearanceStore _store;
  Appearance _appearance;

  Appearance get appearance => _appearance;

  Future<void> choose(Appearance appearance) async {
    _appearance = appearance;
    notifyListeners();
    await _store.saveAppearance(appearance);
  }
}
