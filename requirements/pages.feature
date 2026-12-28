Feature: Pages

  Rule: Every entry of a list opens its page

    @ui
    Scenario Outline: An entry of a list opens its page
      Given the user opens the section "<section>"
      When the user presses the entry "<entry>"
      Then the page "<entry>" opens

      Examples:
        | section   | entry         |
        | Jobs      | Nightly tests |
        | Projects  | acme-app      |
        | Workflows | release       |
        | Workflows | train-ranker  |
        | Skills    | ios-release   |
        | Devices   | mac-studio    |

    @ui
    Scenario: A repo of a project opens its files
      Given the user opens the section "Projects"
      And the user presses the entry "acme-app"
      When the user presses the entry "acme/app"
      Then the page "Files" opens
      And the page shows "package.json"

    @ui
    Scenario: The work of a runner opens its task
      Given the user opens the page of the runner "mac-studio"
      When the user presses the entry "Ship release 2.4"
      Then the page "Ship release 2.4" opens

    @ui
    Scenario: The list of workspaces leads to the devices
      Given the user opens the section "Projects"
      And the user opens the list of workspaces
      When the user presses "Devices"
      Then the page "Devices" opens

  Rule: Every page leads back to where it was opened

    @ui
    Scenario Outline: The way back leads to the list
      Given the user opens the section "<section>"
      And the user presses the entry "<entry>"
      When the user goes back
      Then the page "<section>" opens

      Examples:
        | section   | entry                         |
        | Tasks     | Ship release 2.4              |
        | Tasks     | Clean up old feature branches |
        | Jobs      | Nightly tests                 |
        | Projects  | acme-app                      |
        | Workflows | release                       |
        | Workflows | train-ranker                  |
        | Skills    | ios-release                   |
        | Devices   | mac-studio                    |

    @ui
    Scenario Outline: The pages of a project lead back to the project
      Given the user opens the section "Projects"
      And the user presses the entry "acme-app"
      And the user presses "<button>"
      When the user goes back
      Then the page "acme-app" opens

      Examples:
        | button       |
        | Browse files |
        | Requirements |

    @ui
    Scenario: The rules of a project lead back to the project
      Given the user opens the section "Projects"
      And the user presses the entry "acme-app"
      And the user presses the entry "Rules"
      When the user goes back
      Then the page "acme-app" opens

    @ui
    Scenario: The terminal of a runner leads back to the runner
      Given the user opens the page of the runner "mac-studio"
      And the user presses "Open terminal"
      When the user goes back
      Then the page "mac-studio" opens

    @ui
    Scenario: A closed terminal leads back to its runner
      Given the user opens the page of the runner "mac-studio"
      And the user presses "Open terminal"
      When the user presses "Close terminal"
      Then the page "mac-studio" opens

    @ui
    Scenario: The pairing code leads back to the devices
      Given the user opens the section "Devices"
      And the user presses "Pair a device"
      When the user goes back
      Then the page "Devices" opens

    @ui
    Scenario: A device that waits for an approval leads back to the devices
      Given the device "mac-mini" waits for an approval
      When the user goes back
      Then the page "Devices" opens

    @ui
    Scenario: A cancelled pairing leads back to the devices
      Given the user opens the section "Devices"
      And the user presses "Pair a device"
      When the user presses "Cancel"
      Then the page "Devices" opens

  Rule: A late answer never takes the user away from the page they went to

    @ui
    Scenario: A workspace that opens late opens no page
      Given the app server answers late
      And the user opens the section "Projects"
      And the user opens the list of workspaces
      And the user chooses the workspace "personal" in the list
      When the user goes to the section "Devices"
      And the late answer comes
      Then the page "Devices" opens

    @ui
    Scenario Outline: A late decision about a new device opens no page
      Given the app server answers late
      And the device "mac-mini" waits for an approval
      And the user presses "<decision>"
      When the user goes to the section "Tasks"
      And the late answer comes
      Then the page "Tasks" opens

      Examples:
        | decision |
        | Approve  |
        | Reject   |

  Rule: What opens over a page closes without changing anything

    @ui
    Scenario Outline: What the user opened closes again
      Given the user opens the section "<section>"
      When the user presses "<opening>" and then "<closing>"
      Then the page looks the same as before

      Examples:
        | section  | opening      | closing |
        | Settings | Add          | Cancel  |
        | Devices  | Change role  | Cancel  |
        | Devices  | Add a device | Close   |

    @ui
    Scenario: The list of workspaces closes again
      Given the user opens the section "Projects"
      And the user opens the list of workspaces
      When the user presses "Close"
      Then the page looks the same as before

    @ui
    Scenario: The changed files beside a chat close again
      Given the user opens the page of the task "Ship release 2.4"
      When the user presses "Changed files" and then "Close changes"
      Then the page looks the same as before

    @ui
    Scenario: A file beside a chat closes again
      Given the user opens the page of the task "Ship release 2.4"
      And the user opens the changed file "ios/fastlane/lanes/release.rb"
      When the user presses "Close file"
      Then the page looks the same as before

    @ui
    Scenario: A screenshot in full size closes again
      Given the chat of "Ship release 2.4" shows the screenshot "login.png"
      And the user opens the screenshot in full size
      When the user presses "Close"
      Then the page looks the same as before
