@CNV-01
Feature: Publish a canvas version
    In order to keep every change of a canvas
    As an Agent
    I want each publish to add a version and never replace one

    @S1 @RN-01 @RN-02 @RN-05
    Scenario: The first publish creates the canvas
        Given the team "studio" has no canvas "2026-12-05-standup"
        When the agent publishes a valid document with meta.date "2026-12-05", meta.slug "standup" and meta.title "Stand-up Dec 5"
        Then the team "studio" has the canvas "2026-12-05-standup" with current version 1
        And the canvas title is "Stand-up Dec 5"
        And the canvas has 6 frames and 3 actions
        And the answer has slug "2026-12-05-standup", version 1 and the canvas URL

    @S2 @RN-03 @RN-05 @RN-06
    Scenario: The same date and slug adds a version
        Given the canvas "2026-12-05-standup" has version 1 with the title "Stand-up Dec 5"
        When the agent publishes the same date and slug with the title "Stand-up Dec 5, revised" and the note "risks reviewed"
        Then the canvas has current version 2 and the title "Stand-up Dec 5, revised"
        And version 2 has the note "risks reviewed" and the author "agent"
        And version 1 is unchanged

    @S3 @RN-04
    Scenario: An invalid document writes nothing
        Given the team "studio" has no canvas
        When the agent publishes a document with a block of type "banana"
        Then the answer is an error that contains "type \"banana\" unknown. Known:"
        And the team has no canvas, no version and no project

    @S4 @RN-07
    Scenario: The stored transcript is redacted
        Given a Meet transcript next to the canvas.json, with a redact rule from "vitamin" to "that's good. Hi" and the note "[greetings and personal chat omitted]"
        When the agent publishes the canvas.json from its path
        Then the version stores the line "[greetings and personal chat omitted]" in place of the redacted lines
        And the stored transcript does not contain "vitamin"
        And the canvas has a transcript

    @S5 @RN-08
    Scenario: A stale base version is refused
        Given the canvas "2026-12-05-standup" has current version 3
        When a publish arrives with base version 2
        Then the answer is an error that says another version was published meanwhile
        And the canvas still has current version 3

    @S6 @RN-01 @RN-09
    Scenario: Two teams use the same key
        Given the team "studio" has the canvas "2026-12-05-standup" at version 1
        When an agent of the team "acme" publishes a document with the same date and slug
        Then the team "acme" has its own canvas "2026-12-05-standup" at version 1
        And the canvas of "studio" stays at version 1

    @S7 @RN-06
    Scenario: Warnings stay on the version
        Given a valid document where frame "risks" has the owner "zeca", who is not in people
        When the agent publishes it
        Then the publish succeeds
        And the version keeps the warning "owner \"zeca\" does not exist in people"
