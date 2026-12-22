This is going to be the general form of IHDL that compiles down to SIHDL

So what does this add on compared to regular IHDL

By priority:

FIRST THINGS
[ ] - Bit operators (and, xor, or, not, ==, !=)
[ ] - RTL level expressions
[ ] If/else if on bits, case statements, for loops

Bit operators are self explanatory, so let's do RTL level expressions first, with processes

Name: process(triggers) // A process with no triggers is purely combinatorial
{
// Somewhat rusty/vhdl inspired processes
reg Name: bit[7:0]; // Or you can do reg Name := ... for setting an initial value :3
};

Let's do some examples tbh, first with something non-sequential and ... maybe a bit simple for our cases

// Assume we have the following ports
// in A: bit[7:0], in B: bit[7:0], in Ci: bit, out S: bit[7:0], out Co: bit
Add: process()
{
// Do the very simple first parts of a sum
var early_carries = A and B;
var partials = A xor B;

    var c = Ci;
    var s: bit[7:0];
    for i in 0:7 { // We can reuse range syntax here, saying 0:7 as 0 to 7 (inclusive)
        s[i] = partials[i] xor c;
        c = (c if partials[i]) || early_carries[i];
        // Do we ever want to allow early breaking?
    }

    S := sums;
    Co := c;

}

// Hmm, we can do something with a program counter here
Counter: process(Clock) {
reg count: bit[7:0];

    if (Reset) {
        // Force synchronous reset - it'll make synthesis so so much easier for now and we can add async later
        count <- b'0000_0000';
    } else if (Load) {
        count <- In;
    } else {
        // For right now we are assuming an "incremented" signal either from another process/combinatorial logic/or another module
        // Handling arithmetic will come after a first step - otherwise that adder before would've been rather simple lol
        count <- Incremented;
    }
    Out := count;

}

Consider the following syntax for declaring a match as being "parallel"

```
//
unique match Value {
    b'xxx1' => {}
    b'xx1x' => {}
    b'x1xx' => {}
    b'1xxx' => {}
}
```

Also, for the moment, array folding is restricted to what does not touch the public interface of a module.
