import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';
import 'package:agent_orchestration/shared/data/repository/unconfirmed_work_repository.dart';
import 'package:flutter/foundation.dart';

final class FakeUnconfirmedWorkRepository extends ChangeNotifier
    implements UnconfirmedWorkRepository {
  FakeUnconfirmedWorkRepository([
    List<UnconfirmedItem> items = const <UnconfirmedItem>[],
    this.saveConfirmed,
  ]) : _items = List<UnconfirmedItem>.of(items);

  final Future<void> Function()? saveConfirmed;

  final List<UnconfirmedItem> _items;
  final List<String> confirmedFingerprints = <String>[];
  Error? refusal;

  @override
  List<UnconfirmedItem> listUnconfirmed() {
    return List<UnconfirmedItem>.unmodifiable(_items);
  }

  @override
  Future<void> confirmItem(UnconfirmedItem shown) async {
    final Error? refused = refusal;
    if (refused != null) {
      throw refused;
    }
    confirmedFingerprints.add(shown.fingerprint);
    _items.remove(shown);
    await saveConfirmed?.call();
    notifyListeners();
  }
}
