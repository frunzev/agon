Feature: Machine roles

  Rule: Any machine can be set up as a runner, a client or both, by app or CLI

    @ui
    Scenario: First launch asks for the machine's role
      Given the app was just installed on "home-pc"
      When the user opens it for the first time
      Then the app asks to choose "Client", "Runner" or "Both"

    @server
    Scenario Outline: A machine is paired with the role chosen for it
      Given the app was just installed on "home-pc"
      When the user chooses "<role>" and pairs "home-pc"
      Then "home-pc" is paired as "<role>"
      And "home-pc" <takes runs>

      Examples:
        | role   | takes runs    |
        | Client | takes no runs |
        | Runner | takes runs    |
        | Both   | takes runs    |

    @ui
    Scenario Outline: Only a client machine shows the app's screens
      Given "home-pc" is paired as "<role>"
      When the user opens the app on "home-pc"
      Then "home-pc" <shows screens>

      Examples:
        | role   | shows screens                |
        | Client | shows tasks and approvals    |
        | Both   | shows tasks and approvals    |
        | Runner | shows only its runner status |

    @runner
    Scenario: A runner keeps working with its window closed
      Given "home-pc" is paired as "Runner"
      When the user closes the app window and later logs in again
      Then the runner on "home-pc" is online and takes runs

    @server
    Scenario: A machine cannot change its own role
      Given "home-pc" is paired as "Runner"
      When "home-pc" claims to be a client
      Then the claim is refused

    @ui
    Scenario: A phone can only be a client
      Given the app was just installed on a phone
      When the user opens it for the first time
      Then the phone is set up as a client without asking

    @cli
    Scenario Outline: The command line sets up a machine with any role
      Given the app was just installed on "home-pc"
      When the user runs the setup command with the role "<role>"
      And the user approves "home-pc" on a paired client
      Then "home-pc" is paired as "<role>"

      Examples:
        | role   |
        | Client |
        | Runner |
        | Both   |

    @cli
    Scenario: The command line works on a machine with no screen
      Given "build-server" has no screen and is reached over SSH
      When the user runs the setup command with the role "Runner"
      And the user approves "build-server" on a paired client
      Then "build-server" is paired as "Runner"

    @cli
    Scenario: The command line shows the fingerprint words to compare
      Given the client "laptop" is paired
      When the user runs the setup command on "home-pc"
      Then the terminal shows the same four fingerprint words as "laptop"

    @cli
    Scenario: An unknown role is refused with the allowed ones
      When the user runs the setup command with the role "Server"
      Then the command fails naming "Client", "Runner" and "Both"
      And nothing is paired

  Rule: A user can change the role of a device that is already paired

    @server
    Scenario Outline: A client changes the role of another device
      Given "home-pc" is paired as "<old role>"
      When the user changes the role of "home-pc" to "<new role>" on "laptop"
      Then "home-pc" is paired as "<new role>"
      And "home-pc" <takes runs>

      Examples:
        | old role | new role | takes runs    |
        | Client   | Both     | takes runs    |
        | Runner   | Client   | takes no runs |
        | Both     | Runner   | takes runs    |

    @server
    Scenario: The last client keeps its role
      Given "laptop" is the only client
      When the user changes the role of "laptop" to "Runner"
      Then the change is refused
      And "laptop" is still a client

    @server
    Scenario: A runner with running tasks keeps its role
      Given "home-pc" is paired as "Runner"
      And an agent works on "home-pc"
      When the user changes the role of "home-pc" to "Client"
      Then the change is refused naming "home-pc"

    @ui
    Scenario: The user picks the new role in the list of devices
      Given "home-pc" is paired as "Runner"
      When the user chooses "Change role" for "home-pc" and picks "Both"
      Then the list shows "home-pc" as a client and runner

  Rule: A device is registered only once

    @server
    Scenario: A device that is already registered cannot pair again
      Given "home-pc" is paired and online
      When "home-pc" tries to pair once more
      Then the pairing is refused naming "home-pc"
      And the list shows "home-pc" once

    @server
    Scenario: A reinstalled device takes its old place
      Given "home-pc" is paired and lost its app data
      When "home-pc" is paired again
      Then the list shows "home-pc" once
      And its old registration no longer works

    @ui
    Scenario: The approval says which registration is replaced
      Given "home-pc" lost its app data and tries to pair again
      When the user looks at the request on "laptop"
      Then the request says that it replaces "home-pc"

  Rule: The Devices page shows only what tells devices apart

    @ui
    Scenario: A row holds the name and short facts
      Given the runner "mini" is online with 1 of 4 slots busy
      When the user opens Devices
      Then the row of "mini" shows its name, its role, four slot squares with one filled and "Online"
      And nothing on the page explains what removing or revoking does

    @ui
    Scenario: Only this device has a line under its name
      Given the user has the devices "laptop" and "mini"
      When the user opens Devices on "laptop"
      Then "This device" stands under "laptop"
      And nothing stands under "mini"

    @ui
    Scenario: All your devices shows where each device is used
      Given the device "mini" is used in the workspaces "acme" and "personal"
      When the user opens Devices
      Then "All your devices" shows "acme, personal" for "mini"

    @ui
    Scenario: Both lists of devices agree that a runner is online
      Given the runner "mini" is online with 1 of 4 slots busy
      And the list of devices was read 5 minutes ago
      When the user opens Devices
      Then the row of "mini" shows its name, its role, four slot squares with one filled and "Online"
      And "All your devices" shows "Online" for "mini"
