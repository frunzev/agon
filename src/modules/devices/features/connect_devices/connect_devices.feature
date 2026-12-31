Feature: Machine communication

  Rule: Communication between machines is highly secure

    @server
    Scenario: The app server stores task details only as ciphertext
      Given the client "laptop" is paired
      When the user saves the task "Fix login" with the details "use OAuth"
      Then the app server holds the details only as ciphertext
      And the app server data does not contain "use OAuth"

    @server
    Scenario: The app server itself refuses an unpaired machine
      Given the machine "stranger" was never paired
      When "stranger" asks the app server for the task list
      Then the request is refused with "the device is not paired"

    @server
    Scenario: A request from a revoked machine is refused
      Given the runner "office-pc" is paired
      And the user revokes "office-pc"
      When "office-pc" asks the app server for its next run
      Then the request is refused with "the device has been revoked"

    @server
    Scenario: A request with a forged signature is refused
      Given the client "laptop" is paired
      When a request claiming to be from "laptop" has a wrong signature
      Then the request is refused

    @server
    Scenario: A replayed old request is refused
      Given the client "laptop" sent a signed request 6 minutes ago
      When the same request is sent again
      Then the request is refused

    @server
    Scenario: A machine joins only after approval on a trusted machine
      Given the client "laptop" is paired
      When the machine "home-pc" asks to join with a pairing code
      Then "home-pc" is not paired until "laptop" approves it

    @ui
    Scenario: Both machines show the same fingerprint words when pairing
      Given the client "laptop" is paired
      When the machine "home-pc" asks to join with a pairing code
      Then "laptop" and "home-pc" show the same four fingerprint words

  Rule: A machine joins only after the user confirms the words on both

    @ui
    Scenario: The joining machine asks whether the words match
      Given "laptop" approved the machine "home-pc"
      When "home-pc" shows the four fingerprint words
      Then "home-pc" asks the user whether "laptop" shows the same words
      And "home-pc" has not joined yet

    @ui
    Scenario: Words that differ stop the joining
      Given "home-pc" asks whether the words match
      When the user answers that they differ
      Then "home-pc" does not join
      And "home-pc" keeps nothing of that account

    @server
    Scenario: Words that differ end the request on both machines
      Given the client "laptop" is paired
      When the machine "home-pc" asks to join with a pairing code
      And the user answers on "home-pc" that the words differ
      Then "laptop" can no longer approve "home-pc"
      And "home-pc" can ask again with a new pairing code

    @runner
    Scenario: A server cannot make a machine join by itself
      Given a false app server tells "home-pc" that it is approved
      When the user has not confirmed the words on "home-pc"
      Then "home-pc" sends that server none of its data

  Rule: A pairing code lets in one machine, once and briefly

    @server
    Scenario: A used pairing code lets in nobody else
      Given "home-pc" asked to join with a pairing code
      When the machine "stranger" uses the same code
      Then "stranger" gets no answer

    @server
    Scenario: An old pairing code lets in nobody
      Given "laptop" showed a pairing code 6 minutes ago
      When "home-pc" uses that code
      Then "home-pc" gets no answer

    @ui
    Scenario: A pairing code is too long to be guessed
      When the user starts to pair a machine on "laptop"
      Then "laptop" shows a code of ten characters in two groups of five

  Rule: Every device proves that a trusted device let it in

    @runner
    Scenario: A device the app server added by itself is refused
      Given the app server lists the device "stranger" as paired
      And no trusted device signed for "stranger"
      When "stranger" connects to the runner "office-pc"
      Then "office-pc" refuses the connection

    @runner
    Scenario: A device whose keys were swapped is refused
      Given "laptop" signed for the keys of "phone"
      When the app server names other keys for "phone"
      Then "office-pc" refuses a connection with those keys

    @runner
    Scenario: The app server cannot turn a client into a runner
      Given "laptop" was let in as a client only
      When the app server lists "laptop" as a runner
      Then "laptop" refuses to work as a runner

    @server
    Scenario: An approval dated far ahead is refused
      Given the runner "office-pc" is paired
      When "laptop" approves "office-pc" again with a date 30 days ahead
      Then the request is refused with "the approval of the device is dated in the future"

  Rule: A device that cannot prove who let it in is paired again

    @ui
    Scenario: A device from an older version asks to be paired again
      Given "laptop" was paired before devices proved who let them in
      When the user opens the app on "laptop"
      Then the app says to pair "laptop" again
      And it offers to enter a pairing code

    @ui
    Scenario: The message leaves once the device is paired again
      Given the app says to pair "laptop" again
      When a trusted device lets "laptop" in
      Then the app asks for no pairing any more
      And the workspaces of "laptop" are shown

    @ui
    Scenario: The device starts once it can prove who let it in
      Given the app says to pair "laptop" again
      When "laptop" can prove who let it in and the user presses "Try again"
      Then the app asks for no pairing any more
      And the workspaces of "laptop" are shown

  Rule: A device that was revoked can be paired again

    @ui
    Scenario: The start page of a revoked device takes a new pairing code
      Given "tablet" was revoked, so the app server is closed to it
      When the user opens the app on "tablet"
      Then it offers to enter a pairing code

    @ui
    Scenario: A revoked device works again once a trusted device lets it in
      Given "tablet" was revoked, so the app server is closed to it
      And the user opens the app on "tablet"
      When a trusted device lets "tablet" in
      Then the app asks for no pairing any more
      And the workspaces of "tablet" are shown

  Rule: Data that comes from another device is set aside, never opened

    @runner
    Scenario: A data folder that comes to a new computer stays shut
      Given the data folder of the paired "old-mac" comes to "new-mac"
      When "new-mac" starts with that data folder
      Then the start is refused, the data belongs to another device
      And nothing in the data folder on "new-mac" has changed

    @runner
    Scenario: The new computer is paired as a device of its own
      Given the data folder of the paired "old-mac" comes to "new-mac"
      When the user lets "new-mac" set that data aside
      Then every file of that data is still on "new-mac"
      And "new-mac" is paired as a device of its own
      And "old-mac" is still paired

    @ui
    Scenario: The app says that the data belongs to another device
      Given the data folder on "laptop" comes from another device
      When the user opens the app on "laptop"
      Then the app says that this data belongs to another device
      And it says that pairing "laptop" deletes nothing

    @ui
    Scenario: The data is set aside once the user says so
      Given the app says that this data belongs to another device
      When the user presses "Pair this device"
      Then the app sets the data aside once
      And it deletes nothing

    @ui
    Scenario: Trying again leaves the data where it is
      Given the app says that this data belongs to another device
      When the user presses "Try again"
      Then the app starts again without setting the data aside
      And it deletes nothing

  Rule: The app says plainly why a machine cannot be reached

    @ui
    Scenario: The user reads why a machine cannot be reached
      Given neither the network nor the internet links "laptop" to "office-pc"
      When the user opens "office-pc" on "laptop"
      Then the app says that this device cannot reach "office-pc"
      And it says to check the internet connection of both machines

    @ui
    Scenario: The message leaves when the machines can connect again
      Given the app says that "office-pc" cannot be reached
      When "laptop" moves to the network of "office-pc"
      Then the message is gone
      And "office-pc" shows as online

    @ui
    Scenario: The start page names the connection while the server is silent
      Given "phone" cannot reach the app server
      When the user opens the app on "phone"
      Then the app asks to check the internet connection of "phone"

    @ui
    Scenario: The devices name the connection while the server is silent
      Given "phone" cannot reach the app server
      When the user opens the section "Devices" on "phone"
      Then the app asks to check the internet connection of "phone"

  Rule: Machines on one network need no computer in between

    @runner
    Scenario: Machines on the same network link directly
      Given the client "laptop" and the runner "office-pc" share a network
      When "laptop" connects to "office-pc"
      Then the connection is direct

    @link
    Scenario: A link between machines on one network never leaves it
      Given the client "laptop" and the runner "office-pc" share a network
      And "office-pc" also has an address outside that network
      When "laptop" connects to "office-pc"
      Then "laptop" uses only the address on the shared network
      And the relay carried nothing
      And the link is encrypted

    @link
    Scenario: The address a machine shares names only that machine
      Given the runner "office-pc" is on the network "office"
      When "office-pc" shares its address
      Then every place in the address belongs to "office-pc"

  Rule: Machines on different networks connect through a relay

    @link
    Scenario: A runner on another network connects with no router setup
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      When "laptop" connects to "office-pc"
      Then "laptop" and "office-pc" are linked
      And the connection goes through the relay
      And "laptop" sent nothing straight to the network "office"

    @link
    Scenario: A machine answers another network only through the relay
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      And a changed app on "laptop" writes to every network
      When "laptop" connects to "office-pc"
      Then the connection goes through the relay
      And "office-pc" sent nothing straight to the network "cafe"

    @link
    Scenario: A blocked direct link goes through the relay
      Given the client "laptop" and the runner "office-pc" share a network
      And a direct link between them is blocked
      When "laptop" connects to "office-pc"
      Then the connection goes through the relay

    @link
    Scenario: A link outlives a move to another network
      Given "laptop" and "office-pc" are linked on one network
      When "office-pc" moves to another network
      Then words still pass between "laptop" and "office-pc"
      And the connection goes through the relay

    @ui
    Scenario: A terminal opens on a runner on another network
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      When the user opens a terminal on "office-pc"
      Then the terminal of "office-pc" accepts commands

  Rule: A machine connects across networks only while the user allows it

    @runner
    Scenario: A new machine starts with it off
      Given the runner "office-pc" was set up for the first time
      Then "office-pc" connects only on its own network

    @ui
    Scenario: The user turns it on before pairing a new machine
      Given the new machine "laptop" asks for a pairing code
      When the user turns on "Connect across networks" there
      Then "laptop" connects across networks

    @ui
    Scenario: The user turns it on while the app server does not answer
      Given the app server does not answer "laptop"
      When the user turns on "Connect across networks" there
      Then "laptop" connects across networks

    @ui
    Scenario: The user turns connecting across networks off
      Given "Connect across networks" is on in the settings of "laptop"
      When the user turns it off
      Then the settings of "laptop" show it off
      And it is still off after "laptop" restarts

    @link
    Scenario: While it is off a machine calls no other network
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      And "laptop" does not connect across networks
      When "laptop" connects to "office-pc"
      Then the connection fails
      And the relay never hears from "laptop"

    @link
    Scenario: While it is off a machine answers no other network
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      And "office-pc" does not connect across networks
      When "laptop" connects to "office-pc"
      Then the connection fails
      And the relay never hears from "office-pc"

    @link
    Scenario: While it is off machines on one network still link encrypted
      Given the client "laptop" and the runner "office-pc" share a network
      And "laptop" does not connect across networks
      When "laptop" connects to "office-pc"
      Then "laptop" and "office-pc" are linked
      And the link is encrypted
      And the relay never hears from "laptop"

    @link
    Scenario: Turning it off ends the links to other networks at once
      Given "laptop" and "office-pc" are linked across two networks
      When the user turns connecting across networks off on "office-pc"
      Then nothing more passes between "laptop" and "office-pc"

  Rule: The relay only passes sealed messages on

    @link
    Scenario: A hostile relay reads nothing
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      And a hostile relay opens everything it carries
      When "laptop" connects to "office-pc"
      Then "laptop" and "office-pc" are linked
      And the relay finds no word of the two machines
      And the relay finds neither machine's key

    @link
    Scenario: A hostile relay changes nothing
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      And a hostile relay changes every message it carries
      When "laptop" connects to "office-pc"
      Then the connection fails

    @link
    Scenario: A revoked machine is cut off on every network
      Given "laptop" and "office-pc" are linked across two networks
      When the user revokes "laptop"
      Then nothing more passes between "laptop" and "office-pc"

  Rule: A paired machine links again by itself after its address changed

    @link
    Scenario: A client with a new address links to the runner
      Given the client "laptop" and the runner "home-pc" are paired
      And the network gave "laptop" a new address
      When "laptop" connects to "home-pc"
      Then "laptop" and "home-pc" are linked
      And the user entered no new code

  Rule: Paired machines stay linked whatever happens on the way

    @doorkeeper
    Scenario: A stranger who copies every message cuts nobody off
      Given "laptop" and "server" are linked
      When a stranger sends copies of every message from many addresses
      Then every word of "laptop" still reaches "server"
      And every word of "server" still reaches "laptop"

    @doorkeeper
    Scenario: A machine with a new address during such an attack is found
      Given a stranger sends copies of every message from many addresses
      When the network gives "laptop" a new address
      Then "server" is linked to "laptop" again within 2 seconds

    @doorkeeper
    Scenario: A clock that was wrong locks no machine out
      Given the clock of "laptop" was 4 minutes ahead
      When the clock is set right and the app on "laptop" starts again
      Then "server" is linked to "laptop" again within 2 seconds

    @link
    Scenario: A phone whose app slept is linked again
      Given the client "phone" and the runner "home-pc" are paired
      And the system took the connection of "phone" while its app slept
      When "phone" connects to "home-pc"
      Then "phone" and "home-pc" are linked
      And the user entered no new code

  Rule: The link of a machine tells a stranger nothing about itself

    @link
    Scenario: A stranger's message gets no answer
      Given the runner "home-pc" waits for its machines
      When the machine "stranger" sends "hello" to the address of "home-pc"
      Then "stranger" gets no answer

    @link
    Scenario: A stranger's call through the relay gets no answer
      Given the runner "home-pc" waits for its machines
      When the machine "stranger" calls "home-pc" through the relay
      Then "stranger" gets no answer

    @link
    Scenario: Broken calls through the relay show only that something is there
      Given "laptop" and "home-pc" are linked across two networks
      When the machine "stranger" sends broken calls to "home-pc" through the relay
      Then "stranger" learns at most that something is there
      And words still pass between "laptop" and "home-pc"

    @doorkeeper
    Scenario: A recorded message sent again later gets no answer
      Given a listener recorded the first message of "laptop" to "home-pc"
      When the listener sends the same message 6 minutes later
      Then the listener gets no answer

    @link
    Scenario: A link shows a listener neither the machines nor the app
      Given a listener records the link of "laptop" and "home-pc"
      When "laptop" connects to "home-pc"
      Then the listener finds neither machine's key in the link
      And the listener does not find the app's name in the link

    @link
    Scenario: A silent caller keeps nobody else waiting
      Given 20 callers reached "home-pc" and then went silent
      When "laptop" connects to "home-pc"
      Then "laptop" and "home-pc" are linked

  Rule: Every link between machines is end-to-end encrypted and verified

    @runner
    Scenario: A listener on the same network sees only ciphertext
      Given the client "laptop" and the runner "office-pc" share a network
      And a listener on the network records their link
      When "laptop" sends the chat message "use OAuth" to "office-pc"
      Then the listener never sees "use OAuth" in readable form

    @runner
    Scenario: A machine posing with the right address but a wrong key fails
      Given the client "laptop" knows the key of the runner "office-pc"
      And an attacker answers at the address of "office-pc" with another key
      When "laptop" connects to "office-pc"
      Then the connection is refused
      And "laptop" sends nothing to the attacker

    @runner
    Scenario: Being on the same network grants no trust
      Given the machine "stranger" is on the network "office" unpaired
      When "stranger" connects to the runner "office-pc"
      Then the connection is refused

    @runner
    Scenario: A message altered on the way is rejected
      Given the client "laptop" and the runner "office-pc" are linked
      When a message from "laptop" is altered on the way
      Then "office-pc" rejects the message

    @server
    Scenario: An unencrypted server address is refused
      Given the app server is on the network "office"
      When the user sets the server address "http://work.example.com"
      Then the address is refused for not being encrypted

  Rule: Zero trust: each machine verifies the other on every connection

    @runner
    Scenario Outline: Both machines prove who they are before any data
      Given the client "laptop" and the runner "office-pc" are paired
      When "<caller>" connects to "<callee>"
      Then "<callee>" verifies the signed key of "<caller>"
      And "<caller>" verifies the signed key of "<callee>"
      And no data flows before both checks pass

      Examples:
        | caller    | callee    |
        | laptop    | office-pc |
        | office-pc | laptop    |

    @runner
    Scenario: Trust is never remembered from an earlier connection
      Given "laptop" connected to "office-pc" yesterday
      When a machine with another key connects as "laptop" today
      Then "office-pc" refuses the connection

    @runner
    Scenario: A machine revoked mid-connection is cut off
      Given the client "laptop" is linked to the runner "office-pc"
      When the user revokes "laptop" from another machine
      Then "office-pc" closes its link to "laptop"

    @runner
    Scenario: A live view ends when the app server stays out of reach
      Given the client "laptop" is linked to the runner "office-pc"
      When the app server stays out of reach for longer than a minute
      Then "laptop" no longer sees the live view of "office-pc"

    @runner
    Scenario: A machine with secure hardware but a plain file key is refused
      Given the machine "home-pc" has secure hardware
      And "home-pc" keeps its key in a plain file
      When "home-pc" asks to pair
      Then the pairing is refused

    @runner
    Scenario: A machine without secure hardware pairs with a file key
      Given the machine "build-server" has no secure hardware
      When "build-server" asks to pair
      Then "build-server" is paired with its key in a protected file

    @server
    Scenario: A machine acting outside its role is refused
      Given the runner "office-pc" is paired
      When "office-pc" tries to approve a push
      Then the approval is refused

  Rule: One device cannot slow down or fill up the app server

    @server
    Scenario: A device that sends too many requests has to wait
      Given the runner "office-pc" is paired
      And "office-pc" has sent as many requests as one device may
      When "office-pc" asks the app server for its next run
      Then the request is refused with "this device sent too many requests, so the app server answers it again in a few minutes"
      And the app server still answers "laptop"

    @server
    Scenario: A device that adds too much in one day is stopped
      Given the client "laptop" is paired
      When "laptop" saves one task of 15 MB after the other
      Then the request is refused with "this device added too much to the app server today"
      And the app server still answers "laptop"

  Rule: Only the user's client machines can read what agents do

    @server
    Scenario: The app server holds agent logs only as ciphertext
      Given the agent of "Fix login" writes "tests pass" to the log
      When the log reaches the app server
      Then the app server holds the log only as ciphertext
      And the app server data does not contain "tests pass"

    @runner
    Scenario: A client of the workspace can watch the agent live
      Given the task "Fix login" runs on "office-pc" in the workspace "acme"
      And the client "laptop" is in "acme"
      When "laptop" watches the run of "Fix login"
      Then "laptop" sees the agent's live log

    @runner
    Scenario: A runner cannot read another runner's run
      Given the task "Fix login" runs on the runner "office-pc"
      When the runner "home-pc" asks to watch the run of "Fix login"
      Then the request is refused

    @runner
    Scenario: A client outside the workspace cannot read the run
      Given the task "Fix login" runs in the workspace "acme"
      And the client "guest-laptop" is not in "acme"
      When "guest-laptop" asks to watch the run of "Fix login"
      Then the request is refused

    @runner
    Scenario: The app server cannot hand out a task for another workspace
      Given the task "Fix login" is saved in the workspace "acme"
      And the runner "office-pc" is in the workspaces "acme" and "home"
      When the app server hands out "Fix login" as a task of "home"
      Then "office-pc" refuses the task and starts no agent

  Rule: A user is told when the app server cannot be reached

    @ui
    Scenario: The devices say that the runners still work
      Given the app server cannot be reached
      When the user opens the section "Devices"
      Then the page shows "Can't reach the app server"
      And the page shows "Runners on this network still work."

    @ui
    Scenario: The devices say it too when there is no runner
      Given the app server cannot be reached
      And the user has no runner
      When the user opens the section "Devices"
      Then the page shows "Can't reach the app server"
      And the page does not show "Runners on this network still work."

    @ui
    Scenario: A runner that answers directly stays online
      Given the app server cannot be reached
      And the runner "mac-studio" answers on its direct link
      When the user opens the section "Devices"
      Then the runner "mac-studio" shows "Online"
      And the slots of "mac-studio" are shown as "1 of 4 busy"

    @ui
    Scenario: The runs of a runner that does not answer wait
      Given the app server cannot be reached
      And the runner "gpu-box" does not answer on its direct link
      When the user opens the section "Devices"
      Then the runner "gpu-box" shows "Unreachable"
      And the slots of "gpu-box" are shown as "Unknown"
      And the page shows "Runs for gpu-box wait until the server is back."

    @ui
    Scenario: A runner on the computer of the app server is gone with it
      Given the app server on "mac-studio" cannot be reached
      When the user opens the section "Devices"
      Then the runner "mac-studio" shows "Unreachable"
      And the slots of "mac-studio" are shown as "Unknown"

    @ui
    Scenario: The computer of the app server does not read online
      Given the app server on "main-mac" cannot be reached
      When the user opens the section "Devices"
      Then the device "main-mac" shows "Seen just now"

    @ui
    Scenario: The user tries at once to reach it again
      Given the app server cannot be reached
      When the user opens the section "Devices"
      And the user presses "Try now"
      Then the app server is reached again
      And the page no longer shows "Can't reach the app server"

  Rule: The user decides what others may do on this computer

    @ui
    Scenario Outline: A permission of this computer is off until the user turns it on
      Given the user opened the permissions of this computer
      And "<permission>" is off there
      When the user turns "<permission>" on
      Then "<permission>" is on the next time the user opens the permissions

      Examples:
        | permission                             |
        | Let agents open pages in your browser  |
        | Let other devices open a terminal here |

    @ui
    Scenario: A computer that runs no tasks has no such permissions
      Given this computer runs no tasks
      When the user opens the settings of this computer
      Then the page shows no permissions of this computer
