import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/host_text.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_section.dart';
import 'package:agent_orchestration/widgets/status_label.dart';

const String alwaysEncryptedText = 'Always encrypted';
const String reachableSitesTitle = 'Sites agents can reach';

class ConnectionsSection extends StatelessWidget {
  const ConnectionsSection({required this.runners, super.key});

  final List<Runner> runners;

  @override
  Widget build(BuildContext context) {
    final Set<String> reachableHosts = <String>{
      for (final Runner runner in runners) ...runner.allowedHosts,
    };

    return PageSection(
      title: 'Connections',
      children: <Widget>[
        ResponsiveList.plain(
          rows: <ListRowData>[
            const ListRowData(
              main: ListRowMain(
                title: 'Between your devices',
                subtitle: <TextSegment>[
                  TextSegment(
                    'Direct when possible, through the relay when not.',
                  ),
                ],
              ),
              end: StatusLabel(
                text: alwaysEncryptedText,
                tone: StatusTone.normal,
                icon: AppIconKind.lock,
              ),
            ),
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
