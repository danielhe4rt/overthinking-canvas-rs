@AST-02
Feature: Member adds an image from the canvas page
    In order to pin evidence where it belongs
    As a Member
    I want to add an image with a caption to an image board of the canvas

    @S1 @RN-01 @RN-05 @RN-06 @RN-07
    Scenario: Paste a screenshot on an image board and point it at a frame
        Given the canvas "2026-12-01-standup" has version 1
        And version 1 has image boards at "/frames/1/body/1" and "/frames/3/body/1"
        And the member is on "/t/studio/c/2026-12-01-standup"
        When the member presses Ctrl+V over the board at "/frames/3/body/1" with a 4 by 3 PNG
        Then the panel shows "New image" with a preview of the PNG
        When the member writes the caption "Broken login"
        And picks the frame at "/frames/4" with the label "riscos"
        And submits the form
        Then version 2 exists with author "me" and the note "image: Broken login"
        And the last item of "/frames/3/body/1" is the image with width 4, height 3 and caption "Broken login"
        And its points_to is anchor "/frames/4" with label "riscos"
        And the member lands on "/t/studio/c/2026-12-01-standup" with the notice "image added"

    @S2 @RN-06
    Scenario: The targeted board moved away in the latest version
        Given the member opened the form on version 1 with target "/frames/3/body/1"
        And version 2 swapped frames 3 and 4, so frame "mensagem" is now at "/frames/4"
        When the member submits an image with the caption "Login **breaks** with an empty password"
        Then version 3 has the image at the end of the first image board "/frames/1/body/1"
        And the board in frame "mensagem" still has 1 item
        And version 3 has the note "image: Login breaks with an empty password"

    @S3 @RN-03 @RN-06
    Scenario: A canvas without an image board gets a new frame
        Given the canvas "2026-12-01-standup" has 6 frames, layout rows and no image board
        When the member clicks "Add image", chooses "screen.png" and writes the caption "Checkout with Pix"
        And chooses "A URL" with "https://code.example.com/app/pull/42"
        And submits the form
        Then version 2 has a frame "images" titled "Images" at "/frames/6"
        And the frame holds one image board with the image
        And its points_to is url "https://code.example.com/app/pull/42"
        And the layout has a new row with "images"

    @S4 @RN-06
    Scenario: The frame id images is already taken
        Given the canvas has a frame "images" without an image board, and no image board anywhere
        When the member adds an image with the caption "screen"
        Then the new version has a frame "images-2" with one image board
        And the version changes list "images-2" as added

    @S5 @RN-02 @RN-04
    Scenario: An empty caption is refused
        When the member submits a PNG with the caption "   " on version 1
        Then the caption field shows an error
        And nothing is sent to WaifuVault
        And the canvas still has 1 version

    @S6 @RN-03 @RN-04
    Scenario: A URL and an item at once are refused
        When the member submits a PNG with points_to_url "https://example.com" and points_to_anchor "/frames/1"
        Then the points_to_url field shows "Choose a URL or an item of the canvas, not both."
        And nothing is sent to WaifuVault

    @S7 @RN-03 @RN-04
    Scenario Outline: A pointer that does not resolve is refused
        When the member submits a PNG on version 1 with <field> "<value>"
        Then the <field> field shows an error
        And nothing is sent to WaifuVault
        And the canvas still has 1 version

        Examples:
            | field             | value             |
            | points_to_anchor  | /frames/40        |
            | points_to_url     | ftp://example.com |
            | version           | 9                 |

    @S8 @RN-07
    Scenario: WaifuVault fails during the upload
        Given WaifuVault answers 502 with the body "bad gateway"
        When the member submits a PNG with the caption "x" on version 1
        Then the file field shows "WaifuVault answered 502: bad gateway"
        And the canvas still has 1 version
