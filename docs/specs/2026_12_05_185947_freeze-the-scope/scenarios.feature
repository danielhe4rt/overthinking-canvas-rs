@SPC-03
Feature: Freeze the scope and read it back
    In order to put the scope of a release into the repository
    As a Member
    I want to freeze the verdicts as tags the agent can read

    Background:
        Given Ana is a member of the team "studio"
        And the product "overthinking-canvas" has a check of the repo "canvas"

    @S1 @RN-03 @RN-05
    Scenario: Freeze stores a tag per decided scenario
        Given "CNV-01/S1" is In
        And "CNV-07/S8" is Out with the reason "backlog"
        And "CNV-07/S9" is Out with the reason "discard"
        When Ana freezes the scope "v1"
        Then the freeze "v1" has the tags "CNV-01/S1" "@v1", "CNV-07/S8" "@backlog" and "CNV-07/S9" "@discard"
        And "CNV-01/S2" has no tag
        And Ana goes back with the toast "Scope v1 frozen"

    @S2 @RN-02
    Scenario: A doubt blocks the freeze
        Given "ENG-07/S3" is a Doubt with the note "tooltip under zoom?"
        When Ana freezes the scope "v1" as JSON
        Then the response is 422 with an error on "release"
        And the product has no freeze

    @S3 @RN-01
    Scenario: A release must be v and a number
        When Ana freezes the scope "first" as JSON
        Then the response is 422 with an error on "release"
        And the product has no freeze

    @S4 @RN-04 @RN-06
    Scenario: The agent reads the latest freeze
        Given the product has the freeze "v1"
        And "CNV-01/S2" is In
        And Ana freezes the scope "v2"
        When the agent calls spec_scope for "overthinking-canvas"
        Then the freeze is "v2" with the tags "CNV-01/S1" "@v2" and "CNV-01/S2" "@v2"
        And the repo "canvas" lists "docs/specs/2026_12_01_181406_publish-canvas-version/scenarios.feature" for "CNV-01"
        And the freeze "v1" is unchanged

    @S5 @RN-06
    Scenario: No freeze yet
        When the agent calls spec_scope for "overthinking-canvas"
        Then the freeze is null
        And the repo "canvas" still lists the scenarios.feature of each spec
