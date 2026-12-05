@AST-01
Feature: Agent uploads an image
    In order to put screenshots and diagrams on an image board
    As an Agent
    I want to upload an image once and get its public URL and size

    @S1 @RN-04 @RN-05
    Scenario: Upload a new image from a path
        Given the team "studio" has no stored images
        And a 5 by 4 PNG exists at "/tmp/canvas/standup/login.png"
        When the agent calls canvas_upload_image with path "/tmp/canvas/standup/login.png"
        Then the daemon sends one PUT to WaifuVault
        And the result has url "https://waifuvault.moe/f/abc/login.png", width 5, height 4 and reused false
        And the result has a sha256 of 64 characters
        And the image is stored with uploaded_by "agent"
        And no canvas was created or changed

    @S2 @RN-03
    Scenario: The same file again is reused
        Given the agent uploaded "/tmp/canvas/standup/login.png" to the team "studio"
        When the agent calls canvas_upload_image with the same bytes saved as "/tmp/canvas/standup/other-name.png"
        Then the result has reused true and the same sha256
        And the daemon sent no new PUT to WaifuVault

    @S3 @RN-01
    Scenario: A text file with an image name is refused
        Given the file "/tmp/canvas/standup/note.png" holds the text "nothing"
        When the agent calls canvas_upload_image with that path
        Then the result is an error "the file is not a png, jpeg, gif or webp image"
        And nothing is sent to WaifuVault

    @S4 @RN-01 @RN-04
    Scenario: The type and size come from the bytes
        Given a 640 by 480 GIF is saved as "/tmp/canvas/standup/capture.png"
        When the agent calls canvas_upload_image with that path
        Then the image is stored with mime "image/gif"
        And the result has width 640 and height 480

    @S5 @RN-06
    Scenario: A path must be absolute and exist
        When the agent calls canvas_upload_image with path "x.png"
        Then the result is an error "path must be an absolute path: x.png"
        When the agent calls canvas_upload_image with path "/tmp/does/not/exist.png"
        Then the result is an error "file does not exist: /tmp/does/not/exist.png"

    @S6 @RN-06
    Scenario: A remote agent sends the image as base64
        Given the agent calls the MCP with a team token from another machine
        When the agent calls canvas_upload_image with path "/tmp/canvas/standup/login.png"
        Then the result is an error "send data (the image as base64) and filename"
        When the agent calls canvas_upload_image with data "data:image/png;base64,iVBORw0..." and filename "diagram.png"
        Then the result has a url, width, height and reused false

    @S7 @RN-02
    Scenario Outline: Images over the size limit are refused
        When the agent sends a <size> image as <source>
        Then the result is an error that starts with "<message>"
        And nothing is sent to WaifuVault

        Examples:
            | size  | source      | message                        |
            | 21 MB | a path      | the image is larger than 20 MB |
            | 12 MB | base64 data | the image is larger than 10 MB |

    @S8 @RN-07
    Scenario: WaifuVault is down
        Given WaifuVault answers 503 with the body "under maintenance"
        When the agent calls canvas_upload_image with path "/tmp/canvas/standup/login.png"
        Then the result is an error "WaifuVault answered 503: under maintenance"
        And no image is stored
