@SPC-01
Feature: Send a spec check
    In order to review the specs of a product against its code
    As an Agent
    I want to send the spec files and the coverage of a repo

    Background:
        Given the team "studio" has no spec product
        And the repo "canvas" has 40 specs in docs/specs and a docs/specs/roles.md

    @S1 @RN-01 @RN-07
    Scenario: The first check creates the product
        When the agent calls spec_check with product "overthinking-canvas", repo "canvas" and commit "234d646"
        Then the answer has specs 40, a check id and doubts 0
        And the url is "http://127.0.0.1:8090/t/studio/specs/overthinking-canvas?repo=canvas"
        And the team "studio" has the product "overthinking-canvas" with one check

    @S2 @RN-03
    Scenario: A spec without Rules is refused
        Given the spec.md of "CNV-01" has no "## Rules" section
        When the agent calls spec_check
        Then the result has isError true
        And an error names "docs/specs/2026_12_01_181406_publish-canvas-version/spec.md" and "CNV-01"
        And the team has no spec product and no check

    @S3 @RN-02 @RN-03
    Scenario: A folder without scenarios.feature is refused
        Given the folder "docs/specs/charts" has a spec.md and no scenarios.feature
        When the agent calls spec_check
        Then the result has isError true
        And an error names "docs/specs/charts" and says the folder needs both files

    @S4 @RN-03
    Scenario: A role that roles.md does not list is refused
        Given the spec "QST-04" lists the role "Guest"
        And roles.md lists Visitor, Member, Admin, Owner, Agent and System
        When the agent calls spec_check
        Then an error names "QST-04" and the role "Guest"

    @S5 @RN-04
    Scenario: Warnings are stored with the check
        Given the spec "LAB-01" has 2 scenarios
        And the coverage has the anchor "CNV-01/S99"
        When the agent calls spec_check
        Then the check is stored
        And the warnings name "LAB-01" with 2 scenarios and the anchor "CNV-01/S99"

    @S6 @RN-06
    Scenario: A dry run stores nothing
        When the agent calls spec_check with dry_run true
        Then the answer has specs 40 and no url
        And the team has no spec product and no check

    @S7 @RN-08
    Scenario: A coverage status outside the list is refused
        When the agent sends the coverage of "CNV-01/S1" with the status "done"
        Then the result has isError true
        And the error says the status must be implemented, partial or missing

    @S8 @RN-05 @RN-09
    Scenario: A second check adds a check, and another team does not see the product
        Given the product "overthinking-canvas" has one check of the repo "canvas"
        When the agent calls spec_check again with commit "03dfa4a"
        Then the product has two checks
        When the agent of the team "acme" calls spec_doubts for "overthinking-canvas"
        Then the result has isError true
        And the error says the product does not exist
