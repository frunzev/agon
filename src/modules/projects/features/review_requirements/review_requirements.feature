Feature: Requirements page

  Rule: Only the user approves a requirement

    @ui
    Scenario: The user approves a scenario
      Given the project has the scenario "A failed task runs again"
      When the user opens "A failed task runs again" on the requirements page
      And the user presses "Approve"
      Then the scenario "A failed task runs again" is approved

    @ui
    Scenario: The user takes an approval back
      Given the user approved the scenario "A failed task runs again"
      When the user opens "A failed task runs again" on the requirements page
      And the user presses "Unapprove"
      Then the scenario "A failed task runs again" is not approved

    @ui
    Scenario: The user approves one of two features with the same file name
      Given the folder "src/modules/tasks/features/retry" has the scenario "A failed task runs again"
      And the folder "src/modules/agents/features/retry" has the scenario "A failed task runs again"
      When the user approves "A failed task runs again" of the folder "src/modules/tasks/features/retry"
      Then the scenario "A failed task runs again" of the folder "src/modules/tasks/features/retry" is approved
      And the scenario "A failed task runs again" of the folder "src/modules/agents/features/retry" is not approved

    @ui
    Scenario: The user says how important a scenario is
      Given the project has the scenario "A failed task runs again"
      When the user opens "A failed task runs again" on the requirements page
      And the user sets the importance of "A failed task runs again" to "High"
      Then the importance of "A failed task runs again" is "High"

  Rule: Agon changes a requirement for the user

    @ui
    Scenario: The user asks Agon about a scenario
      Given the project has the scenario "A failed task runs again"
      When the user opens "A failed task runs again" on the requirements page
      And the user presses "Ask Agon"
      Then the message box of Agon asks about "A failed task runs again"

    @ui
    Scenario: The user deletes a scenario through Agon
      Given the project has the scenario "A failed task runs again"
      When the user opens "A failed task runs again" on the requirements page
      And the user presses "Delete"
      Then the message box of Agon asks to delete "A failed task runs again"
      And the page lists only the scenario "A failed task runs again"

    @ui
    Scenario: The user asks Agon for the first requirements
      Given the project has no requirements
      When the user opens the requirements page
      And the user presses "Ask Agon"
      Then the message box of Agon asks for the first requirements

  Rule: The user finds a scenario on the requirements page

    @ui
    Scenario: The user searches the steps of all scenarios
      Given the scenario "A failed task runs again" has the step "When the user presses Retry"
      And the scenario "A phone joins with a code" has the step "When the phone scans the code"
      When the user opens the requirements page
      And the user searches the requirements for "scans"
      Then the page lists only the scenario "A phone joins with a code"

    @ui
    Scenario: The user shows only what still needs an approval
      Given the user approved the scenario "A failed task runs again"
      And the project has the scenario "A phone joins with a code"
      When the user opens the requirements page
      And the user chooses the filter "Not approved" instead of "Any approval"
      Then the page lists only the scenario "A phone joins with a code"

    @ui
    Scenario: The user shows only one feature
      Given the project has the scenario "A failed task runs again"
      And the feature "pairing.feature" has the scenario "A phone joins with a code"
      When the user opens the requirements page
      And the user chooses the filter "pairing.feature" instead of "All features"
      Then the page lists only the scenario "A phone joins with a code"

    @ui
    Scenario: The user shows only scenarios of one importance
      Given the project has the scenario "A failed task runs again"
      And the scenario "A phone joins with a code" has the importance "High"
      When the user opens the requirements page
      And the user chooses the filter "High" instead of "Any importance"
      Then the page lists only the scenario "A phone joins with a code"

    @ui
    Scenario: The user shows only what nobody checked
      Given an agent checked the scenario "A failed task runs again"
      And the project has the scenario "A phone joins with a code"
      When the user opens the requirements page
      And the user chooses the filter "Not checked" instead of "Any check"
      Then the page lists only the scenario "A phone joins with a code"

    @ui
    Scenario: The user reads a requirement that lies with the code of its feature
      Given the folder "src/modules/tasks/features/retry_task" has the scenario "A failed task runs again"
      When the user opens the requirements page
      Then the page lists only the scenario "A failed task runs again"

    @ui
    Scenario: The user reads the requirements of another repository
      Given the project has the scenario "A failed task runs again"
      And the repository "acme/api" has the scenario "A phone joins with a code"
      When the user opens the requirements page
      And the user chooses the repository "acme/api" instead of "acme/app"
      Then the page lists only the scenario "A phone joins with a code"

    @ui
    Scenario: The user reads the requirements again
      Given the project has the scenario "A failed task runs again"
      When the user opens the requirements page
      And the scenario "A failed task runs again" is replaced by "A phone joins with a code"
      And the user presses "Refresh"
      Then the page lists only the scenario "A phone joins with a code"
