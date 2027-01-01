# Blood compiler faults found during the sequences port

This file records compiler faults found during this port, for Blood developers.
Each section below is one suspected fault with a complete reproducer.

Required contents of each section:

- The smallest complete reproducer, in a code block.
- The `package.blood` of the reproducer.
- The exact commands.
- The output of `blood --version`.
- The operating system and its version.
- The processor architecture.
- The expected output.
- The actual output, with the full messages.
- The workaround.
- Useful notes, including the sizes tried.

No machine or personal identifiers are recorded here. Failing source is never added to the workspace.

## Faults found

None so far. The port compiled and its tests passed with Blood 0.0.25 using the workarounds
that the language guide already describes (`move` parameters for text in a result,
`@overflow(wrap)` for wrapping arithmetic).
