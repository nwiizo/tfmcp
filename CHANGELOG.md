# Changelog

All notable changes to tfmcp are documented in this file.

## [Unreleased]

## [0.3.0] - 2026-12-19

### Added

- Preview the selected MCP tools offline with `tfmcp mcp --list-tools`.
  Unknown categories or tool names stop startup before opening a transport.

### Changed

- Use Terraform 1.17.3 in CI, examples and the container image.
- Build with Rust 1.100.1 and RMCP 3.16.0. Resource responses omit cache
  hints for legacy clients and include them for the 2026-07-28 protocol.

### Fixed

- Use the package version in registry requests and print the CLI version
  without initializing logging.

## [0.2.4] - 2026-10-03

### Added

- Saved destroy plans through `get_terraform_plan` with `destroy=true`. Review
  and apply the same ID, with deletion permissions enforced by both apply and
  destroy endpoints.
- `list_terraform_plans` and `discard_terraform_plan` to inspect saved-plan
  metadata and reclaim the 64-plan capacity without changing infrastructure.
- Retained apply results and recovery guidance for partial failures, timeouts,
  and unknown outcomes. Attempted plans remain non-retryable. Results last for
  the server process lifetime; they do not survive a restart.
- Local development requirements based on Terraform documentation and the
  Terraform in Depth / Terraform at Scale material, ranked by developer jobs.
- A runnable local Web app and opt-in real-provider MCP verification covering
  reviewed deployments, HTTP responses, exact CLI arguments, audit records,
  and teardown, with retained reports and logs.

### Fixed

- Redact sensitive Terraform outputs in both full and named queries. Named
  queries now preserve sensitivity metadata; unreadable state no longer looks
  like a successful empty output result.
- Update rustls to 0.23.45 for RUSTSEC-2026-0285 and adapt MCP configuration
  types to RMCP 3.5.0.
- Send tracing diagnostics to stderr, preserving stdout for MCP messages even
  when audit-log writes fail.
- Route local service and shared logging through the configured subscriber so
  debug messages obey `TFMCP_LOG_LEVEL` and `RUST_LOG`.

### Changed

- `destroy_terraform` now requires a saved destroy `plan_id` and explicit
  `auto_approve=true`, plus dangerous-operation, auto-approve, and deletion
  permissions. It no longer generates and executes an unreviewed destroy plan.
- Merge dependency, GitHub Actions, Debian image digest, and Rust Docker image
  updates. The Rust 1.88 minimum supported version is unchanged.
- Exclude shared agent-directory symlinks from the Cargo package, matching the
  existing exclusion of their documentation and skill targets.
- Run release-gate tests with a disposable home and stripped service credentials.

## [0.2.3] - 2026-09-08

### Added

- Saved local plans with opaque IDs, target and version metadata, variable-file
  inputs, replacement requests, and refresh-only previews. Review, detailed
  analysis, and PR summaries can all reuse the same plan without replanning.
- Local execution preparation reports configuration validity, required provider
  lockfiles, workspace/backend information, and absent versus unreadable state.
- Bounded, non-interactive asynchronous execution for init, plan, saved-plan
  apply, validation, and execution preparation, with a configurable timeout.
- Saved-plan application reports its exit code and checks resulting state
  resource addresses. Previously attempted plans cannot be applied again.

### Fixed

- Update `h2` to 0.4.19 to address RUSTSEC-2026-0258 and replace the yanked
  `chacha20` 0.10.1 dependency with 0.10.2.
- Parse actual Terraform JSON UI events, reject malformed/incomplete plans and
  error diagnostics, and use saved-plan JSON for attribute-level analysis.
- Redact sensitive resource and output values before returning plan results;
  preserve replacement action ordering and replacement-causing attribute paths.
- Require review for resource or output changes instead of treating a low risk
  score as approval. Unreadable state no longer reports preparation as ready.
- Return failed operations as MCP tool errors while retaining structured failure
  results and recording failed tool-call metrics.

### Changed

- `apply_terraform` now requires a saved `plan_id` and `auto_approve=true`, with
  both existing dangerous-operation and auto-approve gates enabled. It no longer
  generates an unreviewed plan or waits for interactive input. A changed target,
  workspace, backend metadata, Terraform version, lockfile, or plan file blocks
  application. Plan IDs expire on server restart; at most 64 plans are retained.
- Include saved-plan generation in the default toolset and plan analysis/review
  in the Terraform toolset, so local workflows can use a consistent toolset.
- Keep routine Rust CI on the shortest useful path by removing duplicate Linux
  builds, non-blocking coverage upload, publish dry-runs, and heuristic
  architecture scans from every push.
- Compile-check Windows and macOS while retaining the complete test suite on
  Linux; release packaging, audit, coupling, and duplicate checks remain in the
  local release gate.
- Run RustSec audits on dependency changes and weekly schedules, and publish
  multi-platform OCI images in a tag-only workflow on native AMD64 and ARM64
  runners. A guarded manual rebuild path reuses an existing release version
  only when its runtime build inputs still match the tagged source.
- Pin third-party GitHub Actions to immutable commit SHAs, minimize token
  permissions, cancel stale CI runs, and enable grouped Dependabot updates.
- Add a repository-managed pre-commit hook for quick, change-aware local checks.
- Update the locked Rust dependency graph, including RMCP 3.1.2, and adopt the
  current compatible major releases of `axum-server`, `tower-http`, and `which`
  without raising the Rust 1.88 MSRV.
- Use Rust 1.97.1 for local development and release builds while retaining a
  dedicated Rust 1.88 MSRV check.
- Correct the Terraform taint deprecation warning for future major versions.
- Build containers from digest-pinned Rust 1.97.1 and Debian Trixie images,
  download Terraform once in an architecture-aware stage, and keep download
  utilities out of the final image.
- Align the root and example Terraform version files with Terraform 1.15.8,
  matching CI and container builds.
- Refresh the embedded Terraform GitHub Actions example with an explicit runner,
  read-only permissions, full action SHAs, and Terraform 1.15.8.
- Move Windows compatibility checks to the explicit Windows Server 2025 runner;
  Ubuntu 24.04 and macOS 15 remain the stable explicit runner baselines.
- Make manual OCI runs non-publishing by default so container changes can be
  validated on native multi-platform runners without lengthening routine CI.
- Keep Cargo package inspection in the release gate instead of routine CI, and
  rotate the affected Rust cache to remove stale package-staging paths.

## [0.2.2] - 2026-08-13

v0.2.2 updates tfmcp to RMCP 3.0.1 and aligns its advertised MCP surface with
the stable 2026-07-28 protocol while preserving older client compatibility.

### Added

- MCP 2026-07-28 server discovery and per-request protocol negotiation through
  RMCP's modern lifecycle.
- Structured JSON content for successful JSON-returning tools while retaining
  the existing text content for clients that consume it.
- Five-minute public cache hints on tool, resource, resource-template, and
  resource-read results.

### Changed

- Updated RMCP from 1.8 to 3.0.1 and migrated handler response, resource, and
  Streamable HTTP configuration types to the RMCP 3.x API.
- Serve MCP 2026-07-28 Streamable HTTP requests without protocol-level
  sessions, including when legacy session mode is configured.
- Stop advertising prompt support because tfmcp does not implement prompt
  retrieval; tools and resources remain the supported guidance surfaces.
- Validate MCP 2026-07-28 discovery, result discriminators, cache hints,
  structured tool results, capability metadata, and sessionless HTTP behavior
  in end-to-end tests.
- Reduce the crates.io package by excluding repository-only agent and CI
  assets, and remove duplicate package verification from release automation.

## [0.2.1] - 2026-07-26

v0.2.1 consolidates the completed v0.2.x work into one stable release while
preserving tfmcp's local-first Terraform workflows.

### Added

- Public and private Terraform Registry tools, including the
  `registry-private` toolset and HashiCorp-compatible provider, module, and
  policy aliases.
- Local project inspection, Terraform entrypoint detection, plan review,
  provider lockfile checks, module health analysis, and state safety checks.
- HCP Terraform and Terraform Enterprise read APIs for organizations,
  projects, workspaces, runs, plans, applies, variables, policy sets, variable
  sets, tags, stacks, and private Registry content.
- Explicitly gated HCP/TFE operations, including
  `attach_variable_set_to_workspaces`; operations remain disabled until
  `ENABLE_TF_OPERATIONS=true`.
- Streamable HTTP transport with loopback defaults, health and metrics
  endpoints, stateful/stateless sessions, Host and Origin validation, rate
  limits, TLS file wiring, organization allowlists, and heartbeat control.
- MCP resources including
  `/terraform/providers/{namespace}/name/{name}/version/{version}`.

### Changed

- Updated the tested and containerized Terraform baseline to 1.15.8.
- Updated the declared RMCP SDK baseline to 1.8.
- Set and continuously test the Rust 1.88 MSRV; Docker builds use the same
  locked dependency graph instead of an unpinned nightly toolchain.
- Split MCP protocol/analysis concerns and TFE client operations, configuration,
  encoding, and response handling into narrower modules.
- Consolidated Terraform formatting and refresh wrappers around explicit mode
  enums to remove duplicated control flow.
- Added `cargo coupling` and `similarity-rs` architecture gates to CI and the
  release process.

### Security

- Streamable HTTP validates request origins in every CORS mode and uses
  loopback-only origins by default.
- Removed request-scoped `TFE_TOKEN`, `Authorization`, and `TFE_ADDRESS`
  passthrough. Downstream HCP/TFE calls use only server-configured credentials,
  preventing confused-deputy and token-passthrough behavior.
- HCP/TFE writes, local dangerous operations, and auto-approve remain separate,
  fail-closed gates.
- Organization allowlists reject account-wide and ID-scoped requests whose
  ownership cannot be verified.
- TFE response bodies, HTTP metric routes, and rate-limit session state are
  bounded; sensitive credentials are not returned by status APIs.

## HashiCorp v1.0.x Compatibility

The compatible surface includes `get_plan_json_output`, `get_apply_logs`,
`list_variable_sets`, `attach_variable_set_to_workspaces`,
`read_workspace_tags`, and `list_stacks`. tfmcp also retains capabilities
beyond API mirroring: local Terraform CLI workflows, entrypoint detection,
module health analysis, state safety checks, and local dangerous-operation gates.

[0.3.0]: https://github.com/nwiizo/tfmcp/releases/tag/v0.3.0
[0.2.4]: https://github.com/nwiizo/tfmcp/releases/tag/v0.2.4
[0.2.3]: https://github.com/nwiizo/tfmcp/releases/tag/v0.2.3
[0.2.2]: https://github.com/nwiizo/tfmcp/releases/tag/v0.2.2
[0.2.1]: https://github.com/nwiizo/tfmcp/releases/tag/v0.2.1
