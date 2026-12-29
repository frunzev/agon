use crate::feature_model::Scenario;
use crate::literal_replacement::{
    LiteralReplacements, replace_scenario_literals,
};

const ROW_VALUE_SEPARATOR: &str = ", ";

pub(crate) fn expand_outline(
    outline: &Scenario,
    header: &[String],
    rows: &[Vec<String>],
) -> Vec<Scenario> {
    let mut expanded_scenarios = Vec::new();
    for row in rows {
        let mut placeholder_values = LiteralReplacements::new();
        for (placeholder_name, value) in header.iter().zip(row) {
            let placeholder = format!("<{placeholder_name}>");
            placeholder_values.insert(placeholder, value.clone());
        }

        let row_values = row.join(ROW_VALUE_SEPARATOR);
        let expanded = replace_scenario_literals(outline, &placeholder_values);
        expanded_scenarios.push(Scenario {
            name: format!("{} ({row_values})", outline.name),
            ..expanded
        });
    }
    expanded_scenarios
}
