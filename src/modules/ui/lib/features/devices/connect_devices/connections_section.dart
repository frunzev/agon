import 'package:agent_orchestration/features/devices/connect_devices/network_reach_switch.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/network_reach_repository.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/host_text.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/widgets.dart';

const String alwaysEncryptedText = 'Always encrypted';
const String reachableSitesTitle = 'Sites agents can reach';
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

class ConnectionsSection extends StatelessWidget {
  const ConnectionsSection({
    required this.runners,
    required this.networkReachRepository,
    super.key,
  });

  final List<Runner> runners;
  final NetworkReachRepository networkReachRepository;

  @override
  Widget build(BuildContext context) {
    final Set<String> reachableHosts = <String>{
      for (final Runner runner in runners) ...runner.allowedHosts,
    };

    return PageSection(
      title: 'Connections',
      children: <Widget>[
        NetworkReachSwitch(
          networkReachRepository: networkReachRepository,
          rowsBefore: const <ListRowData>[_betweenDevicesRow],
          rowsAfter: <ListRowData>[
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
}
