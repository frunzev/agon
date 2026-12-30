import 'package:agent_orchestration/features/main_window/api.dart';
import 'package:agent_orchestration/shared/data/models/network_reach.dart';
import 'package:agent_orchestration/shared/data/repository/network_reach_repository.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:flutter/widgets.dart';

const String connectAcrossNetworksLabel = 'Connect across networks';
const String _connectAcrossNetworksHint =
    'When off, only devices on the same network can connect, '
    'and no relay is used.';

class NetworkReachSwitch extends StatelessWidget {
  const NetworkReachSwitch({
    required this.networkReachRepository,
    this.rowsBefore = const <ListRowData>[],
    this.rowsAfter = const <ListRowData>[],
    super.key,
  });

  final NetworkReachRepository networkReachRepository;
  final List<ListRowData> rowsBefore;
  final List<ListRowData> rowsAfter;

  @override
  Widget build(BuildContext context) {
    return SavedSwitch(
      label: connectAcrossNetworksLabel,
      hint: _connectAcrossNetworksHint,
      readSaved: _readIsAnyNetworkChosen,
      save: _saveIsAnyNetworkChosen,
      rowsBefore: rowsBefore,
      rowsAfter: rowsAfter,
    );
  }

  Future<bool> _readIsAnyNetworkChosen() async {
    final NetworkReach saved = await networkReachRepository.readNetworkReach();
    return saved == NetworkReach.anyNetwork;
  }

  Future<void> _saveIsAnyNetworkChosen({required bool isOn}) {
    return networkReachRepository.chooseNetworkReach(
      isOn ? NetworkReach.anyNetwork : NetworkReach.sameNetworkOnly,
    );
  }
}
