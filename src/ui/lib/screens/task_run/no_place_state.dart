import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/agent_place.dart';
import 'package:agent_orchestration/presentation/agent_place_text.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/empty_state.dart';

const String openDevicesLabel = 'Open devices';

class NoPlaceState extends StatelessWidget {
  const NoPlaceState({
    required this.place,
    required this.onOpenDevices,
    super.key,
  });

  final AgentPlace place;
  final VoidCallback? onOpenDevices;

  @override
  Widget build(BuildContext context) {
    final VoidCallback? openDevices = onOpenDevices;

    return EmptyState(
      title: describeMissingPlaceTitle(place),
      message: describeMissingPlaceDetail(place),
      action: openDevices == null
          ? null
          : AppButton.secondary(
              label: openDevicesLabel,
              onPressed: openDevices,
            ),
    );
  }
}
