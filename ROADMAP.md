# Identify the running server and choose a tool set

When a registry lookup fails, an operator needs to correlate the request
with the installed binary and reproduce the problem without enabling extra
Terraform operations.

## v0.3.0

Use the package version for the registry user agent and the CLI. Handle
help and version requests before logging starts. Include separate examples
for local analysis and an MCP session with the default tool set.
Run `tfmcp mcp --toolsets default --list-tools` before starting a transport.
Use the same router and filter as discovery. Check a known allowlist, a
misspelled category, an unknown tool and an empty selection. Invalid input
must exit with code 2 without printing a partial list.

## Next

Compare the preview to discovery on both stdio and HTTP in the same test.
Keep tool visibility separate from permission to change infrastructure.
Verify that listing an operation cannot bypass an approval gate.
