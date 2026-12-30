import 'package:agent_orchestration/features/devices/connect_devices/device_lead.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/presentation/device_data_text.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';
import 'package:agent_orchestration/shared/widgets/lists/item_action.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter/widgets.dart';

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
