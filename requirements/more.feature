Feature: More

  Rule: A phone opens every section without a tab of its own from More

    @ui
    Scenario Outline: A section opens from More
      Given the app runs on a phone
      When the user opens "<section>" from More
      Then the phone shows the page "<section>"

      Examples:
        | section   |
        | Workflows |
        | Skills    |
        | Rules     |
        | Devices   |
        | Settings  |

    @ui
    Scenario: The user switches the workspace from More
      Given the app runs on a phone
      When the user opens "Switch workspace" from More
      And the user chooses the workspace "personal" in the list
      Then More says that the workspace "personal" is open

  Rule: The app shows no audit log

    @ui
    Scenario Outline: No section of the app is an audit log
      When the user opens the section "<section>"
      Then the page shows no audit log

      Examples:
        | section   |
        | Approvals |
        | Tasks     |
        | Jobs      |
        | Projects  |
        | Workflows |
        | Skills    |
        | Rules     |
        | Devices   |
        | Settings  |

    @ui
    Scenario: A phone lists no audit log under More
      Given the app runs on a phone
      When the user opens the section "More"
      Then the page shows no audit log
