This describes the general overview of the compilation pipeline :3

1. Compile time elaboration/loop unrolling
    - Elaborate out constants, split arrays into multiple ports/variables/signals/registers (because for the moment they
      are all static indexed)
    - Unroll all loops
2. Vector normalization
    - Normalize bit vector signal ranges such that they are all down to 0 -- and then normalize all indexing of them
      for the same purpose
3. RTL Synthesis
    - Synthesize out all the statements into discrete components (using the component generator)

Then from here - we either emit a SIHDL zip file or we go straight into SIHDL compilation.
