import 'package:agent_orchestration/shared/data/models/appearance.dart';

abstract interface class AppearanceStore {
  Future<Appearance?> readAppearance();

  Future<void> saveAppearance(Appearance appearance);
}
