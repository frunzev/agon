import 'package:agent_orchestration/shared/data/models/network_reach.dart';
import 'package:agent_orchestration/shared/data/repository/network_reach_repository.dart';

final class FakeNetworkReachRepository implements NetworkReachRepository {
  FakeNetworkReachRepository({required this.savedReach});

  NetworkReach savedReach;

  @override
  Future<NetworkReach> readNetworkReach() async => savedReach;

  @override
  Future<void> chooseNetworkReach(NetworkReach reach) async {
    savedReach = reach;
  }
}
