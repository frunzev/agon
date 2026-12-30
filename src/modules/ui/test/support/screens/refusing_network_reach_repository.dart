import 'dart:async';

import 'package:agent_orchestration/shared/data/models/network_reach.dart';
import 'package:agent_orchestration/shared/data/repository/network_reach_repository.dart';

import 'planned_refusal.dart';

final class RefusingNetworkReachRepository implements NetworkReachRepository {
  RefusingNetworkReachRepository({required this.savedReach});

  final PlannedRefusal readRefusal = PlannedRefusal();
  final PlannedRefusal choiceRefusal = PlannedRefusal();
  NetworkReach savedReach;
  Completer<void>? heldChoice;

  @override
  Future<NetworkReach> readNetworkReach() {
    return readRefusal.refuseOr(() async => savedReach);
  }

  @override
  Future<void> chooseNetworkReach(NetworkReach reach) {
    return choiceRefusal.refuseOr(() async {
      await heldChoice?.future;
      savedReach = reach;
    });
  }
}
