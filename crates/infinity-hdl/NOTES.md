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
        c = (partials[i] ?? c) or early_carries[i];
        // Do we ever want to allow early breaking?
    }

    S := sums;
    Co := carry_ins[8];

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

Alright, let's start setting up a formal grammar akin to what we have for the structural form, in fact let's just
straight up start with that and allow more complicated expressions :3

```
Module := ModuleDeclaration ModuleStatement*;

ModuleDeclaration := 'module' Path ';' ;

ModuleStatement := ImportStatement
                |  PortStatement
                |  SignalStatement
                |  SignalInitialization
                |  ConstantStatement
                |  RoutingStatement
                |  EntityStatement
                |  Process
                |  ';' // Allow no ops
                ;

ImportStatement := 'import' Path 'as' IDENT ';' ;

PortStatement := 'port' Direction IDENT ':' SynthType ';' ;

SignalStatement := 'signal' IDENT ':' SynthType ';' ;

SignalInitialization := 'signal' IDENT ':=' Expression ';'

RoutingStatement := Expression ':=' Expression ';'

ConstantStatment := 'const' IDENT '=' Expression;

// Start with a more complicated expression syntax
Expression := Primary
           |  'not' Expression
           |  '(' Expression ')'
           |  Expression Index
           |  Expression '..' Expression
           |  Expression '||' Expression
           |  Expression 'and' Expression
           |  Expression 'or' Expression
           |  Expression 'xor' Expression
           |  Expression '==' Expression
           |  Expression '!=' Expression
           |  Expression 'if' Expression ('else' Expression)?
           |  Expression ':' Expression // A general "range" expression
           |  Expression 'as' Type
           ;

Primary := IDENT
        |  NUMBER // a number specifically meant to be used fo
        |  STRING // a binary/octal/decimal/hex string representing a value
        |  '*' // Explicitly no connection - this might change in the future
        ;

// Indexing is symmetric for arrays and 
Index := '[' Expression ']' ;

EntityStatement := IDENT ':' Ident GenericList? ConnectionList ';'

GenericList := '<' (GenericParameter (',' GenericParameter)*)? '>' ;

GenericParameter := IDENT ':=' Expression ; // Allow arbitrary expressions for generic parameters

ConnectionList := '(' (Connection (',' Connection)*)? ')' ;

Connection := IDENT (':=' | '=>') Expression ; // => is meant specifically for builtin component outputs that opt into it and it means create a separate net (allowing fo

Path := IDENT ('.' IDENT)*;

Direction := 'in' | 'out' | 'inout' ;

SynthType := BaseSynthesizableType
           |  SynthType VectorDeclaration?
           |  '[' SynthType ';' Expression ']' // Go for rust style array declarations
           ;

BaseSynthesizableType := 'bit' ; // Only support the bit type for synthesis now, later will come 'signed' and 'unsigned' which will also be able to be used for indexing into stuff

BaseType := 'number'
         |  'range'
         |  BaseSynthesizableType
         ;

Type := BaseType
     |  Type VectorDeclaration?
     |  '[' Type ';' Expression ']'
     ;

VectorDeclaration := '[' Expression ']' ; // We will actually support reversed ranges and what not, and maybe we should support syntactic sugar such that x[8] resolves to [7:0] automatically

Process := IDENT ':' process '(' Expression? ')' '{' UnconditionalProcessStatement* '}' ; // Only one expression can be used for a processes sensitivity


UnconditionalProcessStatement := ProcessStatement
                              |  RegisterDeclaration // Registers must be declared at the top level
                              |  RoutingStatement    // Routing to outside the process cannot happen conditionally (maybe we will change this, and do some sort of relay like thing eventually)
                              ; 

RegisterDeclaration := 'reg' IDENT ':' SynthType ';' // Only allow synthesizable types for registers
                    |  'reg' IDENT '<-' Expression ';'
                    ;

ProcessStatement := VariableDeclaration
                 | ConstantStatement
                 | RegisterAssignment
                 | VariableAssignment
                 | IfStatement
                 | MatchStatement
                 | ForLoop
                 | Block
                 | ';'
                 ;

VariableDeclaration := 'var' IDENT ':' SynthType ';' // Assumed to be all 'x' at this point
                    |  'var' IDENT '=' Expression ';'
                    ;
                    
RegisterAssignment := Expression '<-' Expression ';'

VariableAssignment := Expression '=' Expression ';

IfStatement := 'if' Expression Block ('else' 'if' Expression Block)* ('else' Block);

MatchStatement := 'match' Expression '{' MatchArm* '}'

MatchArm := Expression (',' Expression)* '=>' Block
         |  'default' '=>' Block
         ;

ForLoop := 'for' IDENT 'in' Expression Block;

Block := '{' ProcessStatement* '}';
```