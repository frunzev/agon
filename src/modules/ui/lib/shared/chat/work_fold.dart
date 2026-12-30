import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/clickable.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:flutter/widgets.dart';

class WorkFold extends StatefulWidget {
  const WorkFold.open({required this.title, required this.lines, super.key})
    : _startsOpen = true;

  const WorkFold.closed({required this.title, required this.lines, super.key})
    : _startsOpen = false;

  final String title;
  final List<Widget> lines;
  final bool _startsOpen;

  @override
  State<WorkFold> createState() => _WorkFoldState();
}

class _WorkFoldState extends State<WorkFold> {
  late bool _isOpen = widget._startsOpen;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.only(left: AppSpacing.space4),
      decoration: BoxDecoration(
        border: Border(
          left: BorderSide(
            color: context.colors.line,
            width: AppBorders.selected,
          ),
        ),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Semantics(
            button: true,
            expanded: _isOpen,
            child: Clickable(onTap: _toggle, child: _buildTitle(context)),
          ),
          if (_isOpen) const SizedBox(height: AppSpacing.space2),
          if (_isOpen) ...spaceVertically(widget.lines, AppSpacing.space1),
        ],
      ),
    );
  }

  Widget _buildTitle(BuildContext context) {
    return ConstrainedBox(
      constraints: const BoxConstraints(minHeight: AppSpacing.space5),
      child: Row(
        spacing: AppSpacing.space2,
        children: <Widget>[
          AppIcon(
            _isOpen ? AppIconKind.chevronDown : AppIconKind.chevronRight,
            size: AppIconSize.chevron,
            color: context.colors.inkMuted,
          ),
          Expanded(
            child: Text(widget.title, style: context.textStyles.smallMuted),
          ),
        ],
      ),
    );
  }

  void _toggle() {
    setState(() => _isOpen = !_isOpen);
  }
}
