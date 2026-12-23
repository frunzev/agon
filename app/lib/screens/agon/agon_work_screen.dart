import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_stage.dart';
import 'package:agent_orchestration/agon/agon_work.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/work_fields.dart';
import 'package:agent_orchestration/screens/agon/typed_text.dart';
import 'package:agent_orchestration/screens/workflow_builder/workflow_preview.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/fact_list.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

class AgonWorkScreen extends StatelessWidget {
  const AgonWorkScreen({
    required this.stage,
    required this.deviceRepository,
    super.key,
  });

  final AgonStage stage;
  final DeviceRepository deviceRepository;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(listenable: stage, builder: _buildPage);
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final AgonWork? work = stage.work;
    if (work == null) {
      return const SizedBox.shrink();
    }

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: work.heading,
          summary: const <TextSegment>[TextSegment('Agon is writing this.')],
        ),
        FactList(
          facts: <Fact>[
            for (final ItemField field in work.fields)
              Fact.content(term: field.label, content: TypedText(field.text)),
          ],
        ),
        if (work.kind == AgonItemKind.workflow)
          WorkflowPreview(
            steps: work.steps,
            connections: work.drawnConnections,
            deviceNames: DeviceNames(deviceRepository.listDevices()),
          ),
      ],
    );
  }
}
