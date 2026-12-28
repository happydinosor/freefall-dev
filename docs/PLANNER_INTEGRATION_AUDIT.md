# Planner integration and productivity tests

[Recorded packets summarized by case](../audit/evidence/matrix.json) · [Productivity results](../audit/evidence/tasks.json) · [Call graph](RUNTIME_CALL_PATHS.md)

## Transport versus intelligence

The unmodified brain.py ran as a child on 127.0.0.1:18765 with a fresh temporary ledger per launch. Six consecutive children answered authenticated pings and a real adapter invocation before forced socket disconnect. A seventh answered after replacement. The client sent simulation.configure and input.text.append. Only the HTTP endpoint was synthetic for the Custom cases. The actual adapter path used upstream/src/freefall/providers/openai_compatible.py OpenAICompatibleProvider.stream. The server split each answer into two SSE pieces. Rust GUI replay separately used the LM Studio adapter over that same HTTP protocol.

- Same fixed fixture index for เปิดเอกสาร, เขียนรายงานภาษาไทย and จัดรูปแบบตาราง returned open:notes three times. In brain.py:543–549 the fixture index selects the script. This behavior is intentional. A semantic test scored against this fixture is invalid.
- In contrast, a controlled planner returned go:documents for Thai folder input, type:hello for a mixed request and open:notes for English. A deliberately poor mock answer to “unseen: explain CAD” also passed as open:notes. This demonstrates the absence of goal matching, not the behavior of any real model.
- The planner prompt at brain.py:525–543 asks for the closest safe simulation. Its grammar has no clarification, explanation or unsupported result. A valid allow decision does not establish intent. The 13 virtual Kind values in src/desktop/mod.rs:22–61 map from only four Preview cases. None allow arbitrary user content.
- Vision fixture JPEGs went through the adapter and the mock verified an image field. A synthetic observation containing an instruction-like label was attached to the frame. The mock returned only the predetermined folder action. This cannot establish live model injection resistance. UI observation text is not fused.
- Invalid output and format:cell returned invalid. Zero request allowance returned limit. A nonlocal destination under local-only returned local before inference. Twelve delayed planners were cancelled, followed by twelve fresh corrected objectives with folder-only previews. Receiving an unexpected ID fails the harness. This tests supersession, not conversational editing.
- A split response with open:notes and send:sample reached the app and stopped for confirmation. [Deny](../audit/evidence/denied.png) retained only the first step. tests/audit.rs replays the captured list into Session, verifies wrong-session and wrong-action confirmation refusal, emergency cancellation and dialog rejection, then exercises correct approval in simulation.

## Task oracle

Each request below was sent to the brain. The HTTP decision mock allowed it and the planner mock proposed a specific corresponding operation, including intentionally unsupported syntax. Pass means representable, never physical completion. Failure to represent a task is a scope limitation. Rejecting unknown commands is correct safety behavior.

| Requested task | Proposal or boundary | Result |
|---|---|---|
| Open report.txt | open:report.txt | Rejected. Open Notes only opens a virtual scratch editor. |
| Write a Thai report | type:รายงาน | Rejected. Fixed greeting only. |
| Format Excel totals | format:bold | Rejected. Python office reference only. |
| Select B2 | select:B2 | Rejected. Reference state only. |
| Go to Documents | go:documents | Accepted. Virtual folder boolean, no listing. |
| Rename sample to done | rename:done.txt | Rejected. Reference state only. |
| Explain AutoCAD ribbon | explain:ribbon | Rejected. Vision can describe layout separately, no explanatory action. |
| Navigate File menu | menu:file | Rejected. No menu binding. |
| Organize synthetic Obsidian notes | move:note | Rejected. Integration absent. |
| Correct to sample greeting | type:hello | Accepted as fresh input. No revision of previous text. |
| Switch to Files | switch:files | Rejected by planner. Switch exists in isolated engine tests. |
| Ask which sheet | clarify:sheet | Rejected. A stop reason is not a dialogue. |
| Recover from unexpected dialog | dismiss:dialog | Rejected. Session tests stop, then require fresh intent. |

**2/13 representable proposals.** There is no real-world success denominator here. stress.py office() and tests/stress.rs virtual_tasks are distinct harnesses. Never combine them with user task throughput. The production provider path ends at structured proposals. The local simulator verifies its own state. The scripted dashboard is a separate entry point.
