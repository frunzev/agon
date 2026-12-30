import 'package:agent_orchestration/shared/data/models/network_reach.dart';

abstract interface class NetworkReachRepository {
  Future<NetworkReach> readNetworkReach();

  Future<void> chooseNetworkReach(NetworkReach reach);
}
