import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/app_server_group.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/presentation/device_data_text.dart';
import 'package:agent_orchestration/presentation/device_text.dart';
import 'package:agent_orchestration/screens/devices/device_lead.dart';
import 'package:agent_orchestration/widgets/lists/item_action.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';

ListRowData buildDeviceRow({
  required Device device,
  required DeviceId thisDeviceId,
  required AppServerMember? serverMember,
  required List<Widget> metaAfterRole,
  required Widget? end,
  required VoidCallback? onTap,
  required List<ItemAction> menuActions,
}) {
  final bool isThisDevice = device.id == thisDeviceId;
  return ListRowData(
    key: ValueKey<DeviceId>(device.id),
    lead: buildDeviceLead(device.kind),
    main: ListRowMain.monospace(
      title: device.name,
      subtitle: <TextSegment>[
        if (isThisDevice) const TextSegment(thisDeviceLabel),
      ],
    ),
    meta: <Widget>[
      Text(describeDeviceRole(role: device.role, serverMember: serverMember)),
      ...metaAfterRole,
    ],
    end: end,
    onTap: onTap,
    menuActions: menuActions,
  );
}
