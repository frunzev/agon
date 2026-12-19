import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/presentation/identifier_text.dart';
import 'package:agent_orchestration/screens/chat/chat_composer.dart';
import 'package:agent_orchestration/screens/chat/chat_context_panel.dart';
import 'package:agent_orchestration/screens/chat/chat_run_context.dart';
import 'package:agent_orchestration/screens/chat/conversation_view.dart';
import 'package:agent_orchestration/screens/shared/runner_link_route.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/layout_size.dart';
import 'package:agent_orchestration/theme/page_metrics.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/fact_list.dart';
import 'package:agent_orchestration/widgets/gaps.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

const String _noSessionYet = 'Not started yet';
const double _headerHeightShare = 0.4;
const String _showRequirementsLabel = 'Requirements';
const String _hideRequirementsLabel = 'Hide requirements';

class ChatPageLayout extends StatefulWidget {
  const ChatPageLayout({
    required this.runContext,
    required this.conversation,
    required this.runner,
    required this.thisDevice,
    required this.onBack,
    required this.onSend,
    this.requirements,
    super.key,
  });

  final ChatRunContext runContext;
  final Conversation conversation;
  final Runner? runner;
  final Device thisDevice;
  final VoidCallback onBack;
  final MessageSending onSend;
  final Widget? requirements;

  @override
  State<ChatPageLayout> createState() => _ChatPageLayoutState();
}

class _ChatPageLayoutState extends State<ChatPageLayout> {
  bool _showsRequirements = false;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: pagePaddingFor(LayoutSize.of(context)),
      child: LayoutBuilder(builder: _buildFittedPage),
    );
  }

  Widget _buildFittedPage(BuildContext context, BoxConstraints limits) {
    final LayoutSize layoutSize = LayoutSize.of(context);
    final double headerMaximumHeight = limits.maxHeight * _headerHeightShare;
    final Widget chat = Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Expanded(
          child: ConversationView(
            conversation: widget.conversation,
            runnerName: widget.runContext.runnerName,
          ),
        ),
        ChatComposer(onSend: widget.onSend),
      ],
    );

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        ConstrainedBox(
          constraints: BoxConstraints(maxHeight: headerMaximumHeight),
          child: SingleChildScrollView(child: _buildHeader()),
        ),
        const SizedBox(height: pageGap),
        Expanded(
          child: _buildBody(chat: chat, isLarge: layoutSize.isLarge),
        ),
      ],
    );
  }

  Widget _buildBody({required Widget chat, required bool isLarge}) {
    final Widget? requirements = widget.requirements;
    if (_showsRequirements && requirements != null) {
      final Widget board = SingleChildScrollView(child: requirements);
      if (!isLarge) {
        return board;
      }
      return Row(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Expanded(child: chat),
          const SizedBox(width: AppSpacing.space6),
          Expanded(child: board),
        ],
      );
    }
    return Row(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Expanded(child: chat),
        if (isLarge) const SizedBox(width: AppSpacing.space6),
        if (isLarge)
          ChatContextPanel(facts: _buildFacts(), onOpenRun: widget.onBack),
      ],
    );
  }

  Widget _buildHeader() {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: spaceVertically(<Widget>[
        PageHeader(
          title: widget.runContext.agentTitle,
          summary: <TextSegment>[TextSegment(widget.runContext.agentSummary)],
          backLink: BackLink(
            label: widget.runContext.runLabel,
            onPressed: widget.onBack,
          ),
          actions: <Widget>[
            if (widget.requirements != null)
              AppButton.secondary(
                label: _showsRequirements
                    ? _hideRequirementsLabel
                    : _showRequirementsLabel,
                onPressed: () =>
                    setState(() => _showsRequirements = !_showsRequirements),
              ),
          ],
        ),
        if (_showsRunnerLink())
          buildRunnerLinkRoute(
            startName: widget.thisDevice.name,
            endName: widget.runContext.runnerName,
            link: widget.conversation.link,
          ),
      ], pageGap),
    );
  }

  bool _showsRunnerLink() {
    final DeviceId? stepRunner = widget.runContext.currentStep.runner;
    if (stepRunner == null || stepRunner == widget.thisDevice.id) {
      return false;
    }
    return isRunActive(widget.runContext.run);
  }

  List<Fact> _buildFacts() {
    final ChatRunContext runContext = widget.runContext;
    final String? session = runContext.run.agentSession;

    return <Fact>[
      Fact(
        term: 'Task',
        description: <TextSegment>[
          TextSegment(
            '${runContext.task.title} · ${runContext.currentStep.name}',
          ),
        ],
      ),
      Fact(
        term: 'Session',
        description: <TextSegment>[
          if (session == null)
            const TextSegment(_noSessionYet)
          else
            TextSegment.monospace(shortenIdentifier(session)),
        ],
      ),
      ...buildRunnerFacts(
        runner: widget.runner,
        place: runContext.task.agentPlace,
      ),
    ];
  }
}
