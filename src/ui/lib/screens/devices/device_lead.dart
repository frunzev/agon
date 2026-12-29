import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/widgets/lists/row_lead.dart';

RowLead buildDeviceLead(DeviceKind kind) {
  final AppIconKind icon = switch (kind) {
    DeviceKind.computer => AppIconKind.computer,
    DeviceKind.phone => AppIconKind.phone,
  };

  return RowLead(icon: icon, tone: RowLeadTone.muted);
}
