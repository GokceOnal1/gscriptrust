# The Future of GScript

- Work on bugs defined in ```small_bugs.md```
- Work on actual future features defined in following section
- For reference on implementing future features, check the Nystrom book
- Refactor so there are no cyclic references. Ultimate goal: gscript-syntax crate defining the AST generation, then gscript-tree-interpreter for an interpreted version of GScript and gscript-vm for the bytecode VM version of GScript

## Possible Future Features

- Graphics library (WIP)
- Standard library for strings, numbers, lists, etc. (WIP)
- "By definition, the code isn’t in a well-defined state, so there’s no infallible way to know what the user meant to write. The parser can’t read your mind." What if, however, I implemented a way for the parser to read your mind with AI? Food for thought...
- Implement syntactic sugar
- Implement closures/local functions
- Generally just improve classes so that they align with the Nystrom book as reference
- BYTECODE IMPLEMENTATION
