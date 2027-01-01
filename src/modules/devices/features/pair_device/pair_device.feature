Feature: Pairing

  Rule: The user decides which device joins and where it works

    @ui
    Scenario: The user turns a device away
      Given the device "mac-mini" waits for an approval
      When the user presses "Reject"
      Then "mac-mini" is not paired

    @ui
    Scenario: A device works only in the chosen workspaces
      Given the device "mac-mini" waits for an approval
      When the user chooses only the workspace "personal" for the device
      And the user presses "Approve"
      Then "mac-mini" is paired only for the workspace "personal"

    @ui
    Scenario: A new device without a workspace is not paired
      Given the device "mac-mini" waits for an approval
      When the user chooses no workspace for the device
      And the user presses "Approve"
      Then the page shows "Choose at least one workspace"
      And "mac-mini" is not paired

  Rule: The first computer becomes the server without a code

    @ui
    Scenario: The user makes this computer the server
      Given a new computer asks for a pairing code
      When the user presses "Make this computer the server"
      Then the page shows "Account created"
      And the page shows "personal"

    @ui
    Scenario: A phone cannot become the server
      Given a new phone asks for a pairing code
      Then the page does not offer "Make this computer the server"

  Rule: A phone reads the pairing code from a QR code

    @ui
    Scenario: The scanned code is filled in
      Given a new phone asks for a pairing code
      When the user scans the QR code of the pairing code "4F7K2-Q9XMD"
      Then the pairing code on the page is "4F7K2-Q9XMD"

    @ui
    Scenario: A QR code of something else is refused
      Given a new phone asks for a pairing code
      When the user scans a QR code of something else
      Then the page shows "This is not a pairing code"
      And no pairing code is filled in

  Rule: A pairing code is valid only for a few minutes

    @ui
    Scenario: An expired code is no longer shown
      Given the pairing code "4F7K2-Q9XMD" of this device expired
      Then the page shows "This code expired."
      And the page no longer shows "4F7K2-Q9XMD"

    @ui
    Scenario: An expired code is replaced with one press
      Given the pairing code "4F7K2-Q9XMD" of this device expired
      When the user presses "Show a new code"
      Then the page shows a pairing code other than "4F7K2-Q9XMD"

  Rule: A pairing that was interrupted can be finished

    @ui
    Scenario: A phone that was closed while it waited goes on
      Given a new phone was closed while its pairing waited
      When the user opens the app again
      And the user approves the phone on the other device
      Then the page shows "This device is now a client"

    @ui
    Scenario: A new code replaces the pairing that waits
      Given a new phone was closed while its pairing waited
      When the user opens the app again
      And the user scans the QR code of the pairing code "4F7K2-Q9XMD"
      And the user presses "Pair this device"
      Then the page shows "This device is now a client"

  Rule: A paired device opens on the page it is used for

    @ui
    Scenario: A paired phone opens the tasks
      Given a new phone asks for a pairing code
      When the user scans the QR code of the pairing code "4F7K2-Q9XMD"
      And the user presses "Pair this device"
      And the user presses "Done"
      Then the page "Tasks" opens

    @ui
    Scenario: A paired computer that runs tasks opens the devices
      Given a new computer asks for a pairing code
      When the user pastes the link of the pairing code "4F7K2-Q9XMD"
      And the user presses "Pair this Mac"
      And the user presses "Done"
      Then the page "Devices" opens

  Rule: Devices that do not find each other are paired with a link

    @ui
    Scenario: The user copies the link of a pairing code
      Given this device shows the pairing code "4F7K2-Q9XMD"
      When the user presses "Copy pairing link"
      Then the copied link holds the pairing code "4F7K2-Q9XMD"
      And the copied link holds the address where the app server is now

    @ui
    Scenario: A computer reads the pairing code from a pasted link
      Given a new computer asks for a pairing code
      When the user pastes the link of the pairing code "4F7K2-Q9XMD"
      Then the pairing code on the page is "4F7K2-Q9XMD"
      And the computer pairs with the app server named in the link

    @ui
    Scenario: A pasted link without an address is refused
      Given a new computer asks for a pairing code
      When the user pastes a pairing link without an address
      Then the page shows "This pairing code is incomplete"
      And no pairing code is filled in

    @ui
    Scenario: The app says when no app server is on the network
      Given a new computer asks for a pairing code
      But no app server is on its network
      When the user enters the pairing code "4F7K2-Q9XMD" and pairs the computer
      Then the page shows "No app server found on this network, so paste the pairing link"
      And the pairing code on the page is "4F7K2-Q9XMD"

    @server
    Scenario: The link holds the new address after the app server moved
      Given "laptop" hosts the app server
      When the address of "laptop" changes
      Then the pairing link of "laptop" holds the address of "laptop"
      And "mini" can join with that link

    @server
    Scenario: The link holds the address of a backup that took over
      Given "laptop" hosts the app server
      And "desktop" keeps a backup of it
      When "laptop" stops answering
      And "desktop" becomes the active app server
      Then the pairing link of "desktop" holds the address of "desktop"
      And "mini" can join with that link

  Rule: The app server tells the network its keys only while it pairs

    @server
    Scenario: A listener on the network cannot recognise the app server
      Given "laptop" hosts the app server
      When a listener hears "laptop" before and after a restart
      Then the listener finds no key of the app server
      And the listener hears nothing twice

  Rule: A user can connect many runners

    @server
    Scenario: Pairing another runner keeps the paired ones
      Given the runner "office-pc" is paired
      When the user pairs the runner "home-pc"
      Then the paired runners are:
        | runner    |
        | office-pc |
        | home-pc   |

    @ui
    Scenario: The app lists every paired runner
      Given the runners "office-pc" and "home-pc" are paired
      When the user opens the runners screen
      Then the runners screen lists "office-pc" and "home-pc"
