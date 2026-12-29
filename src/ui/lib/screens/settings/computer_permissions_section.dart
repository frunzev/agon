import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/computer_permission.dart';
import 'package:agent_orchestration/data/repository/computer_permission_repository.dart';
import 'package:agent_orchestration/screens/settings/saved_switch.dart';
import 'package:agent_orchestration/widgets/page_section.dart';

const String computerPermissionsTitle = 'Permissions on this computer';

String describeComputerPermission(ComputerPermission permission) {
  return switch (permission) {
    ComputerPermission.openPages => 'Let agents open pages in your browser',
    ComputerPermission.openTerminals =>
      'Let other devices open a terminal here',
  };
}

String describePermissionRisk(ComputerPermission permission) {
  return switch (permission) {
    ComputerPermission.openPages =>
      'Only pages of the project open. A page in your browser can reach the '
          'internet, also where the agent itself cannot.',
    ComputerPermission.openTerminals =>
      'A terminal can do everything you can do on this computer. '
          'Terminals of tasks work without it.',
  };
}

class ComputerPermissionsSection extends StatelessWidget {
  const ComputerPermissionsSection({
    required this.computerPermissionRepository,
    super.key,
  });

  final ComputerPermissionRepository computerPermissionRepository;

  @override
  Widget build(BuildContext context) {
    return PageSection(
      title: computerPermissionsTitle,
      children: <Widget>[
        for (final ComputerPermission permission in ComputerPermission.values)
          SavedSwitch(
            label: describeComputerPermission(permission),
            hint: describePermissionRisk(permission),
            readSaved: () =>
                computerPermissionRepository.readIsAllowed(permission),
            save: ({required bool isOn}) => computerPermissionRepository
                .choosePermission(permission, isAllowed: isOn),
          ),
      ],
    );
  }
}
