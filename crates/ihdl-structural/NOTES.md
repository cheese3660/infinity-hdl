What is this?

This is the base "structural" layer of Infinity HDL, what actually describes Entities on a core level

In this form, each module is compiled down to a file that is like the following

```
module Full.Module.Name;
import builtin.AndGate as AndGate;

port in InSignals: bit[5:0]; // Bit is the only data type in structural IHDL, with inout/in/out being mostly decorative
port out OutSignals: bit[2:0];

signal a_in: bit[1:0]; // Maybe allow inline := declaration here
signal b_in: bit[1:0];

// We do need very basic signal routing as well
a_in := InSignals[5] .. Insignals[2]; // .. is a concat operator (maybe change?)
b_in := InSignals[4] .. Insignals[1];
// Generics still exist here because builtin components as well can have generics, but structural modules don't have
// Generics on their own unless they are marked as builtin -- an extension can add it's own builtins eventually
A: AndGate<InputCount := 2>(
    In := a_in,
    // := for output mapping too because it is saying "alias these signals"
    Out := OutSignals[2]
);

B: AndGate<InputCount := 2>(
    In := b_in,
    Out := OutSignals[1]
);

C: AndGate<InputCount := 2>(
    In := InSignals[3] .. InSignals[0], // Signal operators 
    Out := OutSignals[0]
);
```

The basic operators of structural infinity hdl (s-ihdl) are as follows:

```
.. - concat 2 signals to make one larger signal
|| - alias 2 signals together such that they are the same for the purposes of everywhere they go - this can be implemented using a peg or direct connections when formed into the world
```

So this then makes the grammar of s-ihdl very simple

```
Module := ModuleDeclaration ModuleStatement*;

ModuleDeclaration := 'module' Path ';' ;

ModuleStatement := ImportStatement
                |  PortStatement
                |  SignalStatement
                |  SignalInitialization
                |  RoutingStatement
                |  EntityStatement
                ;

ImportStatement := 'import' Path 'as' IDENT ';' ;

PortStatement := 'port' Direction IDENT ':' SignalType ';' ;

SignalStatement := 'signal' IDENT ':' SignalType ';' ;

SignalInitialization := 'signal' IDENT ':=' SignalExpression ';'

RoutingStatement := SignalExpression ':=' SignalExpression ';'

SignalExpression := SignalPrimary 
                 |  SignalExpression SubSignal?
                 |  SignalExpression '..' SignalExpression
                 |  SignalExpression '||' SignalExpression
                 |  '(' SignalExpression ')'
                 ;

SignalPrimary := IDENT
              |  STRING // a binary/octal/decimal/hex string representing a value
              |  '*' // Explicitly no connection - this might change in the future
              ;

SubSignal := '[' NUMBER (':' NUMBER)? ']' ;

EntityStatement := IDENT ':' Ident GenericList? ConnectionList ';'

GenericList := '<' (GenericParameter (',' GenericParameter)*)? '>' ;

GenericParameter := IDENT ':=' NUMBER ;

ConnectionList := '(' (Connection (',' Connection)*)? ')' ;

Connection := IDENT (':=' | '=>') SignalExpression ; // => is meant specifically for builtin component outputs that opt into it and it means create a separate net (allowing fo

Path := IDENT ('.' IDENT)*;

Direction := 'in' | 'out' | 'inout' ;

SignalType := BaseType VectorDeclaration? ;

BaseType := 'bit' ; // s-ihdl only supports 'bit'

VectorDeclaration := '[' NUMBER ':' NUMBER ']' ;

```