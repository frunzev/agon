import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_lead.dart';

RowLead buildDeviceLead(DeviceKind kind) {
  final AppIconKind icon = switch (kind) {
    DeviceKind.computer => AppIconKind.computer,
    DeviceKind.phone => AppIconKind.phone,
  };

  return RowLead(icon: icon, tone: RowLeadTone.muted);
}
