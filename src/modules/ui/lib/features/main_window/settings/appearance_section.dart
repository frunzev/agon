import 'dart:async';

import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/widgets.dart';

const String appearanceSectionTitle = 'Appearance';
const String colorsLabel = 'Colors';
const String _colorsHint = 'On this device only.';

class AppearanceSection extends StatelessWidget {
  const AppearanceSection({required this.setting, super.key});

  final AppearanceSetting setting;

  @override
  Widget build(BuildContext context) {
    return PageSection(
      title: appearanceSectionTitle,
      children: <Widget>[
        ResponsiveList.plain(
          rows: <ListRowData>[
            ListRowData(
              main: const ListRowMain(
                title: colorsLabel,
                subtitle: <TextSegment>[TextSegment(_colorsHint)],
              ),
              end: ListenableBuilder(
                listenable: setting,
                builder: _buildSelect,
              ),
            ),
          ],
        ),
      ],
    );
  }

  Widget _buildSelect(BuildContext context, Widget? _) {
    return SelectField<Appearance>.filter(
      value: setting.appearance,
      entries: <SelectEntry<Appearance>>[
        for (final Appearance appearance in Appearance.values)
          SelectOption<Appearance>(value: appearance, label: appearance.label),
      ],
      onChanged: (Appearance chosen) => unawaited(setting.choose(chosen)),
    );
  }
}
