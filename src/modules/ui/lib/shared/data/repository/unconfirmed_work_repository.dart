import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';
import 'package:flutter/foundation.dart';

abstract interface class UnconfirmedWorkRepository implements Listenable {
  List<UnconfirmedItem> listUnconfirmed();

  Future<void> confirmItem(UnconfirmedItem shown);
}
