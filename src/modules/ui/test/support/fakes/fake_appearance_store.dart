import 'package:agent_orchestration/shared/data/appearance_store.dart';
import 'package:agent_orchestration/shared/data/models/appearance.dart';

final class FakeAppearanceStore implements AppearanceStore {
  Appearance? _appearance;

  @override
  Future<Appearance?> readAppearance() async => _appearance;

  @override
  Future<void> saveAppearance(Appearance appearance) async {
    _appearance = appearance;
  }
}
