@MCP-03
Feature: Read the block catalog before writing a canvas
    In order to write a valid canvas without reading the whole schema
    As an Agent
    I want a short map of the blocks and the full definition of the ones I pick

    @S1 @RN-01
    Scenario: The compact catalog lists every block
        When the agent calls "canvas_catalog" with no arguments
        Then the result has no isError
        And "primitives" and "components" hold 31 blocks together
        And the component "actions" has the field "items*"
        And each block has its "use" text

    @S2 @RN-02
    Scenario: The compact catalog gives the shape of the document
        When the agent calls "canvas_catalog" with no arguments
        Then document."meta*".fields has "slug*"
        And document."frames*".fields has "body*"
        And definitions has "md", "refs", "color", "owner" and "date"
        And next is "Full fields, items and examples of a block: canvas_catalog { blocks: [\"actions\", \"timeline\"] }."

    @S3 @RN-03
    Scenario: The catalog details the blocks asked for
        When the agent calls "canvas_catalog" with blocks ["counters", "block.columns"]
        Then the result has the keys "counters" and "columns"
        And counters.properties.type.const is "counters"
        And counters.properties.items.items.properties.label.type is "string"
        And columns.examples is a list

    @S4 @RN-04
    Scenario: A block inside a block stays a reference
        When the agent calls "canvas_catalog" with blocks ["columns"]
        Then columns.properties.columns.items.items has "$ref" equal to "#/$defs/block"

    @S5 @RN-05
    Scenario: An unknown block is refused with the known names
        When the agent calls "canvas_catalog" with blocks ["banana"]
        Then the result has isError true
        And the error starts with "block \"banana\" does not exist. Known: kicker"

    @S6 @RN-06
    Scenario: The handshake tells the agent to start with the catalog
        When the agent posts initialize
        Then result.instructions contains "To create one: canvas_catalog, write the canvas.json"

    @S7 @RN-07
    Scenario: A remote agent gets the same catalog
        Given MCP_LOCAL_FILES is false
        And the agent has the token "oc_acme_example" of the team "acme"
        When the agent calls "canvas_catalog" with no arguments
        Then the result is the same as on the local daemon
        And no row is written to the database
