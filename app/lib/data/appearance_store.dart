import 'package:agent_orchestration/data/models/appearance.dart';

abstract interface class AppearanceStore {
  Future<Appearance?> readAppearance();

  Future<void> saveAppearance(Appearance appearance);
}
