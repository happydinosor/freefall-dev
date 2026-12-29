# Provider-driven simulation · internal 0.6.5.1

The frozen v0.6.5-rc.1 remains at c37f9f25c62a607b0cb97902ac0e700fdf7dfd94. Cargo, VERSION and package names use the SemVer prerelease 0.6.6-dev.1. The Windows numeric file version is 0.6.5.1. Use this branch only with synthetic test materials.

## Try a local workflow

1. Start a trusted local model service. Keep Local only enabled. Select a decision model and a planner in AI profiles. Choose real service slots and enter installed identifiers. The two roles may use the same endpoint. No implicit fallback.
2. For example, set the per-task request cap to at least five for the header task. The original three-request default deliberately stops early. The cap includes decision, optional one-shot vision and each planner request.
3. On AI task enter `ช่วยจัดหัวตาราง Excel ให้เป็นตัวหนาและใช้สีพื้นหลังสีฟ้า` or `format header bold and blue`. Select Send text only. Review the proposed target, style and each separate confirmation. Check the four virtual header cells and verified action list. Decline incorrect changes. Use Cancel and revise for a fresh objective.
4. For offline drills keep all three profiles on Fixture. Run the explicit drill control, Overview or Real-time agent. A drill ignores the user's text. It cannot serve as a provider fallback. The automated HTTP server in tests/provider14.py is test infrastructure only.

Brain::submit starts a Session. Brain::dispatch submits a snapshot over Link. brain.py process validates role endpoints, local policy, limits and optional image before dynamic_turn streams a bounded decision and one planner result through the selected adapters. The decision may deny, request clarification or report unsupported. Only a complete structured reply enters Brain::poll. Session::provider_reply validates its binding. Session::pump advances the same real-time session through the separate dynamic reducer. Neither scenario selection nor scripted events determine provider steps.

The supported objective grammar is deliberately bounded. The client derives independently testable goals from user input. The planner chooses among relevant operations, ordering and prerequisites based on observation. Arbitrary natural-language understanding and provider quality are unverified. This is a virtual workspace, with no compatibility claim for Word, Excel or Skydive.

[Protocol](ACTION_PROTOCOL_V2.md) · [Replanning](DYNAMIC_PLANNING.md) · [Objective verification](OBJECTIVE_VERIFICATION.md) · [Voice](VOICE_AGENT_INTEGRATION.md) · [Workspace](VIRTUAL_DESKTOP_STATE.md) · [Evidence](PHASE14_TEST_RESULTS.md)
