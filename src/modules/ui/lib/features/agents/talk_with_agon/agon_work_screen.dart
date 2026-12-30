import 'package:agent_orchestration/features/agents/talk_with_agon/typed_text.dart';
import 'package:agent_orchestration/features/workflows/api.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/agon/agon_work.dart';
import 'package:agent_orchestration/shared/data/repository/agent_catalog_repository.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/work_fields.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/fact_list.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:agent_orchestration/shared/widgets/split_layout.dart';
import 'package:flutter/widgets.dart';

const String _taskTextLabel = 'Details';

class AgonWorkScreen extends StatelessWidget {
  const AgonWorkScreen({
    required this.stage,
    required this.deviceRepository,
    required this.agentCatalogRepository,
    required this.navigation,
    super.key,
  });

  final AgonStage stage;
  final DeviceRepository deviceRepository;
  final AgentCatalogRepository agentCatalogRepository;
  final AppNavigation navigation;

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
        _buildHeader(context, work),
        switch (work.kind) {
          AgonItemKind.task || AgonItemKind.job => _buildTask(work),
          AgonItemKind.workflow => WorkflowPreview(
            steps: work.steps,
            connections: work.drawnConnections,
            deviceNames: DeviceNames(deviceRepository.listDevices()),
            catalog: agentCatalogRepository.catalog,
            addingStepId: stage.addingStepId,
          ),
          AgonItemKind.project ||
          AgonItemKind.skill ||
          AgonItemKind.rule => _buildFacts(work.otherFields),
        },
      ],
    );
  }

  Widget _buildHeader(BuildContext context, AgonWork work) {
    final SectionRoute section = SectionRoute(work.kind.section);
    final String activity = work.kind == AgonItemKind.workflow
        ? 'building'
        : 'writing';

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AppSpacing.space1,
      children: <Widget>[
        BackLinkButton(
          link: BackLink(
            label: work.kind.section.label,
            onPressed: () => navigation.openSection(section),
          ),
        ),
        Semantics(
          header: true,
          child: DefaultTextStyle.merge(
            style: context.textStyles.pageTitle,
            child: TypedText(work.name ?? 'Untitled ${work.kind.wireName}'),
          ),
        ),
        Text(
          '${work.heading} · Agon is $activity it',
          style: context.textStyles.bodyMuted,
        ),
      ],
    );
  }

  Widget _buildTask(AgonWork work) {
    final List<ItemField> facts = <ItemField>[
      for (final ItemField field in work.otherFields)
        if (field.label != _taskTextLabel) field,
    ];

    return SplitLayout(
      proportion: SplitProportion.wideStart,
      start: PageSection(
        title: 'What to do',
        children: <Widget>[
          for (final ItemField field in work.otherFields)
            if (field.label == _taskTextLabel) TypedText(field.text),
        ],
      ),
      end: facts.isEmpty
          ? const SizedBox.shrink()
          : PageSection(
              title: 'How it runs',
              children: <Widget>[_buildFacts(facts)],
            ),
    );
  }

  Widget _buildFacts(List<ItemField> fields) {
    return FactList(
      facts: <Fact>[
        for (final ItemField field in fields)
          Fact.content(term: field.label, content: TypedText(field.text)),
      ],
    );
  }
}
