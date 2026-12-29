# What counts as completion

The local Objective parser in src/objective.rs binds supported instructions to exact typed postconditions. Operation, virtual target, content, style and scope originate with the user. The model can ask for clarification or refuse. It cannot redefine the goal. A blank or unrecognized goal set never verifies. The monitor distinguishes pending, proposed, awaiting approval, simulated, verified step, objective verified, partial, unsupported, clarification, failed and cancelled. An early complete response has no authority.

The executor mutates state. A different method reads the next revision and checks focus, affected cells, name membership, paragraph contents or the operation's other postcondition. The final check evaluates every goal together on an unchanged verified snapshot. A successful focus or selection can leave outstanding goals. An error after verified progress can report partial. The action timeline stores event categories and identifiers. Workspace content is transient, visible in AI task and may be sent to the configured planner within the objective.

## Supported examples

| Input | Required evidence |
|---|---|
| open notes and type บันทึก Project Yara | editor open and focused with exact body |
| edit paragraph 2 Project Mali | second paragraph equals supplied content |
| ช่วยสร้างรายงานการประชุมภาษาไทย | two-paragraph blank Thai meeting template, no invented minutes |
| เปลี่ยนชื่อไฟล์นี้เป็นรายงานประจำเดือนธันวาคม | designated sample.txt removed and requested label present |
| select B2:C3 | current range equals B2:C3 |
| format header bold and blue | every cell A1:D1 has both styles |
| set C3 to Bangkok | C3 contains Bangkok |
| format spreadsheet | missing target and style require clarification. Opening Notes cannot satisfy the objective |

A correction starts a new task. An isolated language change with no document content requires clarification. The virtual workspace cannot explain an arbitrary live screen. Unknown operations stop safely. Unseen names are accepted as literal values in recognized requests. A text prefix is not general semantic understanding. Verify representative paraphrases on the intended local models before relying on this path.
