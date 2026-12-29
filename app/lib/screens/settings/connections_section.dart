import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/network_reach.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/repository/network_reach_repository.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/host_text.dart';
import 'package:agent_orchestration/screens/settings/change_progress.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/widgets/forms/switch_field.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_section.dart';
import 'package:agent_orchestration/widgets/status_label.dart';

const String alwaysEncryptedText = 'Always encrypted';
const String connectAcrossNetworksLabel = 'Connect across networks';
const String reachableSitesTitle = 'Sites agents can reach';
const String _connectAcrossNetworksHint =
    'When off, only devices on the same network can connect, '
    'and no relay is used.';
const ListRowData _betweenDevicesRow = ListRowData(
  main: ListRowMain(
    title: 'Between your devices',
    subtitle: <TextSegment>[
      TextSegment(
        'Directly on the same network. Between networks, a relay passes on '
        'sealed messages that it cannot read.',
      ),
    ],
  ),
  end: StatusLabel(
    text: alwaysEncryptedText,
    tone: StatusTone.normal,
    icon: AppIconKind.lock,
  ),
);

class ConnectionsSection extends StatefulWidget {
  const ConnectionsSection({
    required this.runners,
    required this.networkReachRepository,
    super.key,
  });

  final List<Runner> runners;
  final NetworkReachRepository networkReachRepository;

  @override
  State<ConnectionsSection> createState() => _ConnectionsSectionState();
}

class _ConnectionsSectionState extends State<ConnectionsSection> {
  NetworkReach? _savedReach;
  ChangeProgress _progress = ChangeProgress.idle;

  @override
  void initState() {
    super.initState();
    unawaited(_track(_readSavedReach));
  }

  @override
  Widget build(BuildContext context) {
    final Set<String> reachableHosts = <String>{
      for (final Runner runner in widget.runners) ...runner.allowedHosts,
    };

    return PageSection(
      title: 'Connections',
      children: <Widget>[
        ResponsiveList.plain(
          rows: <ListRowData>[
            _betweenDevicesRow,
            _buildReachRow(),
            if (reachableHosts.isNotEmpty)
              ListRowData(
                main: ListRowMain(
                  title: reachableSitesTitle,
                  subtitle: describeReachableHosts(reachableHosts.toList()),
                ),
              ),
          ],
        ),
      ],
    );
  }

  ListRowData _buildReachRow() {
    final String hint = _progress.problem ?? _connectAcrossNetworksHint;
    final NetworkReach? savedReach = _savedReach;

    return ListRowData(
      main: ListRowMain(
        title: connectAcrossNetworksLabel,
        subtitle: <TextSegment>[TextSegment(hint)],
      ),
      end: savedReach == null ? null : _buildReachToggle(savedReach),
    );
  }

  Widget _buildReachToggle(NetworkReach savedReach) {
    return SwitchToggle(
      semanticLabel: connectAcrossNetworksLabel,
      value: savedReach == NetworkReach.anyNetwork,
      onChanged: _progress.isChanging ? null : _changeReach,
    );
  }

  void _changeReach(bool isAnyNetworkChosen) {
    final NetworkReach chosenReach = isAnyNetworkChosen
        ? NetworkReach.anyNetwork
        : NetworkReach.sameNetworkOnly;
    unawaited(_track(() => _saveReach(chosenReach)));
  }

  Future<void> _saveReach(NetworkReach chosenReach) async {
    await widget.networkReachRepository.chooseNetworkReach(chosenReach);
    await _readSavedReach();
  }

  Future<void> _readSavedReach() async {
    final NetworkReach savedReach = await widget.networkReachRepository
        .readNetworkReach();
    if (mounted) {
      setState(() => _savedReach = savedReach);
    }
  }

  Future<void> _track(PersonAction change) {
    return trackChangeProgress(change: change, showProgress: _showProgress);
  }

  void _showProgress(ChangeProgress progress) {
    if (mounted) {
      setState(() => _progress = progress);
    }
  }
}
