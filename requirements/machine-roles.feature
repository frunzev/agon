Feature: Machine roles

  Rule: Any machine can be set up as a runner, a client or both, by app or CLI

    @ui
    Scenario: First launch asks for the machine's role
      Given the app was just installed on "home-pc"
      When the user opens it for the first time
      Then the app asks to choose "Client", "Runner" or "Client and runner"

    @ui
    Scenario Outline: The new device joins with the role the user picks
      Given the app was just installed on "home-pc"
      When the user opens it for the first time
      And the user picks the role "<role>" and pairs the device
      Then the app says that the device now has the role "<role>"

      Examples:
        | role              |
        | Client            |
        | Runner            |
        | Client and runner |

    @server
    Scenario Outline: A machine is paired with the role chosen for it
      Given the app was just installed on "home-pc"
      When the user chooses "<role>" and pairs "home-pc"
      Then "home-pc" is paired as "<role>"
      And "home-pc" <takes runs>

      Examples:
        | role              | takes runs    |
        | Client            | takes no runs |
        | Runner            | takes runs    |
        | Client and runner | takes runs    |

    @ui
    Scenario Outline: Only a client machine shows the app's screens
      Given "home-pc" is paired as "<role>"
      When the user opens the app on "home-pc"
      Then "home-pc" <shows screens>

      Examples:
        | role              | shows screens                |
        | Client            | shows tasks and approvals    |
        | Client and runner | shows tasks and approvals    |
        | Runner            | shows only its runner status |

    @server
    Scenario Outline: The app opens on a machine of any role
      Given "home-pc" is paired as "<role>"
      When the app on "home-pc" reads the account
      Then nothing of it is refused

      Examples:
        | role              |
        | Client            |
        | Runner            |
        | Client and runner |

    @runner
    Scenario: A runner keeps working with its window closed
      Given "home-pc" is paired as "Runner"
      When the user closes the app window and the app opens at the next login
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
      And the user confirms the words in the terminal
      And the user approves "home-pc" on a paired client
      Then "home-pc" is paired as "<role>"

      Examples:
        | role              |
        | Client            |
        | Runner            |
        | Client and runner |

    @cli
    Scenario: The command line works on a machine with no screen
      Given "build-server" has no screen and is reached over SSH
      When the user runs the setup command with the role "Runner"
      And the user confirms the words in the terminal
      And the user approves "build-server" on a paired client
      Then "build-server" is paired as "Runner"

    @cli
    Scenario: The command line shows the fingerprint words to compare
      Given the client "laptop" is paired
      When the user runs the setup command on "home-pc"
      Then the terminal shows the same four fingerprint words as "laptop"
      And the terminal asks whether the words are the same

    @cli
    Scenario: Words that differ stop the command line setup
      Given the client "laptop" is paired
      When the user runs the setup command on "home-pc"
      And the user answers in the terminal that the words differ
      Then the command fails and "home-pc" is not paired

    @cli
    Scenario: An unknown role is refused with the allowed ones
      When the user runs the setup command with the role "Server"
      Then the command fails naming "Client", "Runner" and "Client and runner"
      And nothing is paired

  Rule: A user can change the role of a device that is already paired

    @server
    Scenario Outline: A client changes the role of another device
      Given "home-pc" is paired as "<old role>"
      When the user changes the role of "home-pc" to "<new role>" on "laptop"
      Then "home-pc" is paired as "<new role>"
      And "home-pc" <takes runs>

      Examples:
        | old role          | new role          | takes runs    |
        | Client            | Client and runner | takes runs    |
        | Runner            | Client            | takes no runs |
        | Client and runner | Runner            | takes runs    |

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
      When the user chooses "Change role" for "home-pc" and picks "Client and runner"
      Then the list shows "home-pc" as a client and runner

  Rule: A workspace keeps a client that can open it, unless that client is revoked

    @server
    Scenario: The only client cannot leave its workspace
      Given "laptop" is the only client of its workspace
      And "home-pc" is a client of another workspace
      When the user takes "laptop" out of its workspace
      Then the change is refused with "add another client first"
      And "laptop" is still in its workspace

    @server
    Scenario: The only client of a workspace stays a client
      Given "laptop" is the only client of its workspace
      And "home-pc" is a client of another workspace
      When the user changes the role of "laptop" to "Runner"
      Then the change is refused with "add another client first"
      And "laptop" is still a client

    @server
    Scenario: Revoking the only client of a workspace deletes no data
      Given only "home-pc" opens the workspace "personal"
      When the user revokes "home-pc"
      Then the data of the workspace "personal" is still stored

    @ui
    Scenario: The page says before that nobody can open a workspace any more
      Given only "tablet" opens the workspace "personal"
      When the user opens Devices
      And the user presses "Revoke" for "tablet"
      Then the page shows "nobody can open 1 of its workspaces any more"

    @ui
    Scenario: The page says nothing when every workspace stays open
      Given the user has the devices "laptop" and "mini"
      When the user opens Devices on "laptop"
      And the user presses "Revoke" for "mini"
      Then the page does not show "nobody can open"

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

  Rule: Only one app at a time works with the data of a device

    @runner
    Scenario: A second start is refused and disturbs nothing
      Given "home-pc" is paired as "Runner"
      When the app is started a second time on "home-pc"
      Then the second start says that the app is already open
      And the runner on "home-pc" is online and takes runs

    @runner
    Scenario: The app starts again once the first one has ended
      Given "home-pc" is paired as "Runner"
      And the app is started a second time on "home-pc"
      When the user closes the app window and the app opens at the next login
      Then the runner on "home-pc" is online and takes runs

    @ui
    Scenario: The start page never offers to delete data that is in use
      Given the app is already open on "home-pc"
      When the user opens the app on "home-pc" a second time
      Then the app says that it is already open
      And the app offers "Try again" but not "Set up this device again"

  Rule: Setting up a device again never deletes its data without asking

    @ui
    Scenario: The app says what is lost before anything is deleted
      Given "home-pc" cannot start because its saved account is damaged
      When the user chooses "Set up this device again"
      Then the app asks "Delete this device's data?" and says that it cannot be undone
      And nothing of "home-pc" is deleted

    @ui
    Scenario: Keeping the data leaves the device as it was
      Given "home-pc" cannot start because its saved account is damaged
      When the user chooses "Set up this device again" and then "Keep data"
      Then nothing of "home-pc" is deleted
      And the app still offers "Try again" and "Set up this device again"

    @ui
    Scenario: Trying again keeps the data and opens the app
      Given "home-pc" cannot start because its saved account is damaged
      When the user chooses "Try again"
      Then nothing of "home-pc" is deleted
      And the app opens as soon as "home-pc" can start

    @ui
    Scenario: The device is set up again only after the user confirms
      Given "home-pc" cannot start because its saved account is damaged
      When the user chooses "Set up this device again" and then "Delete and set up"
      Then the data of "home-pc" is deleted once
      And the app asks to choose "Client", "Runner" or "Client and runner"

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

  Rule: A user chooses which devices a workspace uses

    @ui
    Scenario: A removed device stays paired
      Given the open workspace uses "gpu-box"
      When the user opens the section "Devices"
      And the user presses "Remove" for "gpu-box"
      Then the open workspace no longer uses "gpu-box"
      And "gpu-box" is still paired

    @ui
    Scenario: A paired device is added
      Given the open workspace does not use "gpu-box"
      When the user opens the section "Devices"
      And the user presses "Add a device"
      And the user presses "Add" for "gpu-box"
      Then the open workspace uses "gpu-box"

    @server
    Scenario: Any client of every workspace puts a device back
      Given "laptop" is paired as "Client"
      And "office-pc" is paired as "Runner"
      When the user takes "office-pc" out of its workspace
      And the user adds "office-pc" again on "laptop"
      Then "office-pc" takes runs

    @ui
    Scenario: A computer in no workspace says what to do
      Given the client "laptop" is in no workspace
      When the user opens Devices on "laptop"
      Then the page shows "This device is in no workspace"
      And the page shows how to add "laptop" from another device

  Rule: A device is revoked only after the user confirms it

    @ui
    Scenario: The user confirms
      Given "gpu-box" is still paired
      When the user opens the section "Devices"
      And the user presses "Revoke" for "gpu-box"
      And the user presses "Revoke device"
      Then "gpu-box" is no longer paired

    @ui
    Scenario: The user keeps the device
      Given "gpu-box" is still paired
      When the user opens the section "Devices"
      And the user presses "Revoke" for "gpu-box"
      And the user presses "Keep device"
      Then "gpu-box" is still paired
