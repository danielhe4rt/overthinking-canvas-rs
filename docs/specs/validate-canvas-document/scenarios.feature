@CNV-02
Feature: Validate a canvas document
    In order to fix a draft before anyone sees it
    As an Agent
    I want every error with the path of the field

    @S1 @RN-01
    Scenario: A valid document passes and nothing is stored
        Given the team "studio" has no canvas
        When the agent validates a document with meta.date "2026-12-05" and meta.slug "standup"
        Then the answer has ok true, slug "2026-12-05-standup", no errors and no warnings
        And the team still has no canvas

    @S2 @RN-02
    Scenario: Schema errors name the field
        Given a document with meta.date "05/12/2026", a field "extra" in meta and a frame without "id"
        When the agent validates it
        Then the errors contain "$.meta.date: does not match ^\d{4}-\d{2}-\d{2}$"
        And the errors contain "$.meta: field \"extra\" does not exist in the schema"
        And the errors contain "$.frames[0]: missing \"id\""

    @S3 @RN-03
    Scenario: An unknown block type lists the known ones
        Given a document where frame 1 has a block of type "banana"
        When the agent validates it
        Then the only error starts with "$.frames[1].body[0]: type \"banana\" unknown. Known: kicker, text,"

    @S4 @RN-04
    Scenario: Broken frame references are refused
        Given a schema-valid document where two frames have the id "opening"
        And the tour names the frame "gone"
        And the link 0 goes to the frame "does-not-exist"
        When the agent validates it
        Then the errors contain "repeated frame ids: opening"
        And the errors contain "tour[1]: frame \"gone\" does not exist"
        And the errors contain "links[0].to: frame \"does-not-exist\" does not exist"

    @S5 @RN-05
    Scenario: A missing transcript file is an error
        Given a canvas.json at "/tmp/canvas/standup/canvas.json" with sources.transcript.file "sources/meet.txt"
        And the file "/tmp/canvas/standup/sources/meet.txt" does not exist
        When the agent validates the canvas.json from its path
        Then the error is "sources.transcript.file does not exist: /tmp/canvas/standup/sources/meet.txt"

    @S6 @RN-06
    Scenario: Warnings do not block
        Given a document with the owner "zeca", who is not in people, and one em dash in a title
        When the agent validates it
        Then the answer has ok true
        And the warnings contain "owner \"zeca\" does not exist in people"
        And the warnings contain "1 em dash(es)"

    @S7 @RN-07
    Scenario: A key that exists warns about the next version
        Given the canvas "2026-12-05-standup" exists at v1 with the title "Stand-up Dec 5"
        When the agent validates a document with the same date and slug
        Then the warnings contain "the canvas 2026-12-05-standup already exists (v1, \"Stand-up Dec 5\"); publishing creates v2"
