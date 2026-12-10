What is this for?

This is a library for handling logic world components in subassemblies (in the blotter file format)

This is necessary for infinity hdl because if we compile



```
combinational AND_NAND
(
    in A: bit[7:0], B: bit[7:0];
    out X: bit[7:0], Y: bit[7:0];
)
do {
    X := A and B;
    Y := 
}
```


Do we want to just parse verilog? - no


How do we want to build a blotter file?



We want to be able to place components on children, or on the root, and connect wires between them
I don't think we need to be able to remove a component just yet for this as this is purely constructive