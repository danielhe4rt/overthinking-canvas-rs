@AST-06
Feature: Connect the team WaifuVault bucket
    In order to keep the team's images and exports in one place
    As an Owner
    I want to connect a WaifuVault bucket to the team

    @S1 @RN-03 @RN-04 @RN-05
    Scenario: Connect a bucket
        Given the team "studio" has no bucket
        And WaifuVault knows the bucket token "bkt-team-9f2c", which holds 1 file
        When the owner opens "/t/studio/settings/storage" and pastes " bkt-team-9f2c " and clicks "Connect"
        Then the daemon asks WaifuVault about the token before it saves it
        And the notice is "Bucket connected. It holds 1 file."
        And the page shows "Connected" and "token ending in 9f2c"
        And the database does not hold the token as plain text

    @S2 @RN-01
    Scenario: Uploads use the team bucket
        Given the team "studio" has the bucket "bkt-team-9f2c"
        When a member of "studio" uploads "a.png"
        Then the daemon sends the PUT to the WaifuVault URL followed by "/bkt-team-9f2c"

    @S3 @RN-01
    Scenario Outline: Without a team bucket the server decides
        Given the team has no bucket
        And the server bucket is "<server bucket>"
        When a member uploads "a.png"
        Then the daemon sends the PUT to "<address>"

        Examples:
            | server bucket | address                             |
            | srv-bucket    | https://waifuvault.moe/rest/srv-bucket |
            |               | https://waifuvault.moe/rest         |

    @S4 @RN-03
    Scenario: A token that WaifuVault does not know
        Given WaifuVault answers 400 for the token "nope"
        When the owner pastes "nope" and clicks "Connect"
        Then the bucket field shows "WaifuVault does not know this bucket."
        And the team still has no bucket

    @S5 @RN-02
    Scenario: A member cannot change the bucket
        Given "plain@example.com" is a member of "studio" with role member
        When "plain@example.com" opens "/t/studio/settings/storage"
        Then the page shows the bucket status without the token form
        When "plain@example.com" sends the bucket "bkt-1" to "/t/studio/settings/storage"
        Then the response is 403

    @S6 @RN-06
    Scenario: Disconnect the bucket
        Given the team "studio" has the bucket "bkt-team-9f2c"
        When the owner clicks "Disconnect"
        Then the notice is "Bucket disconnected. New uploads go without a bucket."
        And the page shows "No bucket"
        And the next upload of "studio" does not go to "bkt-team-9f2c"

    @S7 @RN-07
    Scenario: The same image in two teams
        Given the teams "studio" and "acme" have no stored images
        When "studio" uploads "a.png", then "acme" uploads the same bytes, then "studio" uploads them again
        Then the daemon sends two PUTs
        And the upload of "acme" has reused false
        And the second upload of "studio" has reused true
