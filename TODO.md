# TODO

- [ ] Finish up RTL synthesis version 1
    - [ ] Allow reverse vector ranging throughout
    - [ ] Make sure theres no accidental backfeeding in processes
    - [ ] Add in an explicit `#[instant]` attribute to use zero tick buffers and zero tick logic to prevent backfeeding
      compared to blotters
- [ ] Implement better basic compiler frontend
- [ ] Clean up the code wherever possible
    - [ ] Consider moving to bumpalo or oxc_allocator -- meaning each stage likely produces a new AST
        - [ ] Change all strange multilevel matches that have boxes in the way to basic pattern matching
    - [ ] Clean up the AST to enforce more invariants solely through types at the various stages
    - [ ] Separate out process synthesis into a pre-structural-synthesis pass
    - [ ] Extract common code and clean up "utilities"
    - [ ] Document the code better
- [ ] Add in lines showing what all work is being done at each stp
- [ ] "probe" module statement in SIHDL (usage `probe Path;` where path is a signal path relative to this component,
  would be the one higher level "thingy")
- [ ] Test all testable behavior
- [ ] Implement CheeseUtil utilities in both IHDL and SIHDL
- [ ] RTL synthesis version 2
    - [ ] User defined generics
    - [ ] Signed/unsigned vectors
    - [ ] Arithmetic synthesis
    - [ ] Static indexing explosion
- [ ] RTL synthesis version 3
    - [ ] Macros
        - [ ] `macro for`, `macro if`
    - [ ] Enums/State types
    - [ ] Record types
    - [ ] Functions
        - [ ] Structural functions
        - [ ] Combinational functions
    - [ ] Type associated functions
- [ ] (FAR) Other backends?
    - [ ] Logisim? Redstone??? Actual FPGAs?????

# Immediate Priorities

- Merge structural-ihdl and ihdl (and at the same time degenericize the emission)
- 