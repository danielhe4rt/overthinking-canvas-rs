@AST-05
Feature: Share an export on WaifuVault
    In order to send a canvas as a link
    As a Member
    I want to upload the export of a version once and copy its public link

    @S1 @RN-01 @RN-02 @RN-04
    Scenario: A member uploads the export twice
        Given the canvas "2026-12-01-standup" has version 1 and the engine is built
        And the member is on "/t/studio/c/2026-12-01-standup"
        When the member opens "Export" and clicks "Upload to WaifuVault (v1)" two times
        Then the daemon sends one PUT with the file "2026-12-01-standup-v1.html" of type "text/html"
        And both times the notice is "export on WaifuVault: https://waifuvault.moe/f/abc/standup.html"
        And the Export menu shows the "v1 link" with "Copy" and "Open"

    @S2 @RN-03 @RN-04
    Scenario: Each version gets its own link, newest first
        Given the canvas "2026-12-01-standup" has versions 1 and 2
        When the member uploads the export of version 1 and then of version 2
        Then the daemon sends two PUTs
        And the page lists the export of version 2 before the export of version 1

    @S3 @RN-02 @RN-05
    Scenario: The agent uploads the export
        When the agent calls canvas_export with slug "2026-12-01-standup" and destination "waifuvault"
        Then the result has url "https://waifuvault.moe/f/abc/standup.html", reused false and bytes greater than 0
        And the result has no path
        When the agent calls the same again
        Then the result has the same url and bytes, and reused true
        And the daemon sent one PUT in total

    @S4 @RN-01 @RN-05
    Scenario: The agent uploads the export in another language
        Given version 1 has a translation "en"
        When the agent calls canvas_export with destination "waifuvault" and lang "en"
        Then the daemon sends the file "2026-12-01-standup-v1-en.html"

    @S5 @RN-06
    Scenario Outline: A failed upload explains itself and stores nothing
        Given <condition>
        When the member uploads the export of version <version>
        Then the <field> field shows "<message>"
        And no export is stored

        Examples:
            | condition                                  | version | field   | message                            |
            | the canvas has only version 1              | 9       | version | v9 does not exist in this canvas.  |
            | public/build/manifest.json does not exist  | 1       | export  | Run `npm run build`.               |
            | WaifuVault answers 502 with "bad gateway"  | 1       | export  | WaifuVault answered 502: bad gateway |

    @S6 @RN-07
    Scenario: The agent is told that the link is public
        When the agent lists the MCP tools
        Then the canvas_export description says "The WaifuVault URL is public to anyone with the link."
