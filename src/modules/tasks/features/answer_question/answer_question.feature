Feature: Answer question

  Rule: A user answers an agent's question on the Approvals page

    @ui
    Scenario: One press answers the question
      Given the agent of "Fix login" asks "main" or "release"
      When the user opens the Approvals page
      And the user presses "Release"
      Then the agent of "Fix login" gets the answer "release"

    @ui
    Scenario: An empty answer is not sent
      Given the agent of "Fix login" asks "main" or "release"
      When the user opens the Approvals page
      And the user presses "Send"
      Then the page shows "Write an answer first"
      And the question of "Fix login" still waits

    @ui
    Scenario: An answer in the user's own words is sent
      Given the agent of "Fix login" asks "main" or "release"
      When the user opens the Approvals page
      And the user writes the answer "hotfix"
      And the user presses "Send"
      Then the agent of "Fix login" gets the answer "hotfix"

    @ui
    Scenario: The question leads to its task
      Given the agent of "Fix login" asks "main" or "release"
      When the user opens the Approvals page
      And the user presses the entry "Fix login #1"
      Then the page "Fix login" opens
      And the page shows "Which branch should it use?"
