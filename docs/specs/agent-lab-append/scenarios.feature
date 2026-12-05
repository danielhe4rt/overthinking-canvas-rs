@LAB-02
Feature: Append to an agent lab and rebuild its history
    In order to see which change moved the score of an agent
    As an Agent
    I want each addition to a lab to be one version and one entry in its history

    Background:
        Given the canvas "2026-12-01-standup" has version 1
        And version 1 has an agentlab block "booking-agent" with 2 cases and the variant "plain"

    @S1 @RN-01 @RN-05
    Scenario: An added case is a new version and a new history entry
        When the agent calls canvas_lab_append with lab "booking-agent", add cases ["two"] and note "case: two services"
        Then the result has version 2
        And the history of "booking-agent" on version 2 has the entries 1 and 2
        And entry 2 has the note "case: two services" and the author "agent"
        And entry 2 has 3 cases

    @S2 @RN-02
    Scenario: A run with the same case and variant replaces the old one
        Given version 1 has a run of case "clear" and variant "plain" with the reply "See you at 9"
        When the agent appends a run of case "clear" and variant "plain" with the reply "See you at 10"
        Then version 2 has one run of case "clear" and variant "plain"
        And its reply is "See you at 10"
        And entry 1 of the history still has the reply "See you at 9"

    @S3 @RN-03
    Scenario Outline: A refused addition publishes nothing
        When the agent calls canvas_lab_append with <arguments>
        Then the result has isError true
        And the reason contains "<reason>"
        And the canvas still has 1 version

        Examples:
            | arguments                                       | reason                                    |
            | add cases with the same case "clear" as it is    | nothing new                               |
            | add { "title": "No" }                            | add.title does not exist                  |
            | add a run of case "ghost" and variant "plain"    | case "ghost" does not exist               |
            | lab "ghost"                                      | Labs of this canvas: booking-agent        |
            | no note                                          | missing field note                        |

    @S4 @RN-04
    Scenario: A stale base version is refused
        When the agent calls canvas_lab_append with base_version 7 and a new case "two"
        Then the result has isError true
        And the reason is "the latest version is v1: read it again and send base_version 1"
        And the canvas still has 1 version

    @S5 @RN-05
    Scenario: An old version knows only its own past
        Given the agent appended the case "two" as version 2
        When the member opens version 1
        Then the history of "booking-agent" has 1 entry

    @S6 @RN-06
    Scenario: A change outside the lab adds no entry
        Given version 2 changes only the title of the canvas to "Another title"
        When the member opens version 2
        Then the history of "booking-agent" has 1 entry

    @S7 @RN-07
    Scenario: The history tells which cases a new prompt fixed and broke
        Given version 2 changes the prompt of the variant "plain"
        And version 3 adds new runs of the variant "plain"
        And with the new runs the case "clear" goes from fail to pass and the case "late" goes from pass to fail
        When the member compares version 1 with version 3 in the history tab
        Then the entry lists "clear" as fixed and "late" as broke for the variant "plain"
        And the prompt shows a line by line difference
        And version 2 shows the variant "plain" with 2 old recordings

    @S8 @RN-08
    Scenario: An export carries the history only when the lab allows it
        Given the lab "booking-agent" has no export_history
        When the member exports the latest version
        Then the exported HTML has no lab history
        When the agent publishes version 2 with export_history true
        And the member exports the latest version
        Then the exported HTML has the history of "booking-agent" with 2 entries
