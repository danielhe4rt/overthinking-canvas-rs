@ACC-03
Feature: Keep a first account and adopt the data from before teams
    In order to use the daemon right after it starts
    As the System
    I want a first account with a team that holds the old canvases

    @S1 @RN-01 @RN-04 @RN-05
    Scenario: The first start creates the account and adopts the old canvas
        Given INITIAL_USER_NAME is "First Owner" and INITIAL_USER_EMAIL is "First@Example.com"
        And INITIAL_USER_PASSWORD is "password"
        And one canvas has no team
        When the daemon runs "accounts:ensure"
        Then the account "first@example.com" exists
        And its personal team "first-owner" holds the canvas
        And the output says "first@example.com created, team first-owner. 1 canvases"

    @S2 @RN-03
    Scenario: A second start keeps the changed password
        Given the account "first@example.com" exists from INITIAL_USER_*
        And its owner changed the password to "changed-password"
        When the daemon runs "accounts:ensure" again
        Then the output says "already exists"
        And there is 1 account and 1 team
        And "first@example.com" logs in with "changed-password"

    @S3 @RN-02
    Scenario: Without an initial account nothing is created
        Given INITIAL_USER_EMAIL is empty
        When the daemon runs "accounts:ensure"
        Then the command succeeds
        And there are 0 accounts

    @S4 @RN-05 @RN-06 @RN-07
    Scenario: Adopt the old data into a named team
        Given a canvas without a team whose meta.project is "Legacy Ops"
        And an image without a team
        And "owner@studio.test" is a member of the team "studio"
        When I run "teams:adopt OWNER@studio.test --team=studio"
        Then the output says "1 canvases and 1 images moved into studio."
        And the canvas belongs to "studio" under the project "legacy-ops"
        And no image is left without a team

    @S5 @RN-07
    Scenario: A second adoption moves nothing
        Given every canvas and image already has a team
        When I run "teams:adopt owner@studio.test --team=studio"
        Then the output says "0 canvases and 0 images"

    @S6 @RN-06
    Scenario: Adoption refuses an unknown account
        When I run "teams:adopt nobody@example.com"
        Then the command fails with "No account uses nobody@example.com. Sign up at /register first."
