@MCP-01
Feature: MCP endpoint, transport and error shape
    In order to call the canvas tools from Claude Code
    As an Agent
    I want one JSON-RPC endpoint that answers plain JSON and tells me what I got wrong

    Background:
        Given the daemon runs at "http://127.0.0.1:8090"
        And the agent works in the team "studio"

    @S1 @RN-02
    Scenario: The handshake names the server and echoes the protocol version
        When the agent posts initialize with protocolVersion "2025-03-26"
        Then the response is 200
        And result.protocolVersion is "2025-03-26"
        And result.serverInfo.name is "overthinking-canvas"
        And result.capabilities has "tools"
        And result.instructions ends with "You work in the team \"studio\"."

    @S2 @RN-02
    Scenario: An unknown protocol version gets the newest one
        When the agent posts initialize with protocolVersion "1999-01-01"
        Then result.protocolVersion is "2025-06-18"

    @S3 @RN-01
    Scenario: A tool works without a handshake
        Given the agent never sent initialize
        When the agent posts tools/call "canvas_list" with id 7
        Then the response is 200 with content type "application/json"
        And the response has id 7 and a result

    @S4 @RN-03
    Scenario: A notification is accepted without a body
        When the agent posts the notification "notifications/initialized"
        Then the response is 202
        And the body is empty

    @S5 @RN-04
    Scenario: Only POST is supported
        When a client sends GET to "/api/mcp"
        Then the response is 405 with the header "Allow: POST"
        When a client sends DELETE to "/api/mcp"
        Then the response is 405

    @S6 @RN-05
    Scenario Outline: The origin decides who may call from a browser
        When a request arrives with Origin "<origin>" and the method ping
        Then the response is <status>

        Examples:
            | origin                 | status |
            | https://evil.example   | 403    |
            | http://127.0.0.1:8090  | 200    |
            | http://localhost:8090  | 200    |

    @S7 @RN-06
    Scenario Outline: A message the server cannot read is a JSON-RPC error
        When the agent posts <body>
        Then the response is <status>
        And error.code is <code>

        Examples:
            | body                                          | status | code   |
            | the text {"jsonrpc":                          | 400    | -32700 |
            | a batch of two messages                       | 400    | -32600 |
            | the method "resources/list" with id 3         | 200    | -32601 |
            | tools/call "canvas_banana" with id 4          | 200    | -32602 |

    @S8 @RN-07
    Scenario: A refused tool call comes back as a result the agent can read
        When the agent calls "canvas_publish" with no arguments
        Then the response is 200 with no error field
        And result.isError is true
        And content[0].type is "text"
        And content[0].text is the JSON { "error": "send path (absolute path of the canvas.json) or document" }
