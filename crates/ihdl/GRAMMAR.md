```ihdl
module Example;

port in clk: bit[1];
port in a: bit[8];
port in b: bit[8];

port out y: bit[8];

signal t: bit[8];

t := a xor b;

Main: process(clk) {
    reg r: bit[8];
    var next: bit[8];

    next = t;
    if (a[0]) {
        r <- next;
    } else {
        r <- r;
    }

    y := r;
}
```

```ebnf
Module := ModuleDeclaration AttributedModuleStatement* ;

ModuleDeclaration := 'module' Path ';' ;

AttributedModuleStatement := Attributes* ModuleStatement ;

ModuleStatement := ImportStatement
                |  PortStatement
                |  SignalDeclaration
                |  SignalInitialization
                |  ConstantStatement
                |  RoutingStatement
                |  EntityStatement
                |  Process
                |  ';'
                ;

ImportStatement := 'import' Path 'as' Ident ';' ;

PortStatement := 'port' Direction Ident ':' SynthType ';' ;

SignalDeclaration := 'signal' Ident ':' SynthType ';' ;
SignalInitialization := 'signal' Ident ':=' Expression ';' ;

RoutingStatement := Expression ':=' Expression ';' ;

ConstantStatement := 'const' Ident '=' Expression ';' ;

EntityStatement := Ident ':' Ident GenericList? ConnectionList ';' ;

GenericList := '<' GenericParameterList? '>' ;
GenericParameterList := GenericParameter (',' GenericParameter)* ','? ;
GenericParameter := Ident ':=' Expression ;

ConnectionList := '(' ConnectionParameterList? ')' ;
ConnectionParameterList := Connection (',' Connection)* ','? ;
Connection := Ident (':=' | '=>') Expression ;

Process := Ident ':' 'process' '(' Expression? ')' '{' AttributedUnconditionalProcessStatement* '}' ;

AttributedUnconditionalProcessStatement := Attributes* UnconditionalProcessStatement ;

UnconditionalProcessStatement := RegisterDeclaration
                              |  RegisterInitialization
                              |  RoutingStatement
                              |  ProcessStatement
                              ;

RegisterDeclaration := 'reg' Ident ':' SynthType ';' ;
RegisterInitialization := 'reg' Ident '<-' Expression ';' ;

AttributedProcessStatement := Attributes* ProcessStatement ;

ProcessStatement := VariableInitialization
                 |  VariableDeclaration
                 |  ConstantStatement
                 |  RegisterAssignment
                 |  VariableAssignment
                 |  IfStatement
                 |  MatchStatement
                 |  ForLoop
                 |  Block
                 |  ';'
                 ;

VariableDeclaration := 'var' Ident ':' SynthType ';' ;
VariableInitialization := 'var' Ident '=' Expression ';' ;

VariableAssignment := Expression '=' Expression ';' ;
RegisterAssignment := Expression '<-' Expression ';' ;

IfStatement := 'if' Expression Block ('else' 'if' Expression Block)* ('else' Block)? ;

MatchStatement := 'match' Expression '{' MatchArm* '}' ;
MatchArm := 'default' '=>' Block
         |  Expression (',' Expression)* '=>' Block
         ;

ForLoop := 'for' Ident 'in' Expression Block ;

Block := '{' AttributedProcessStatement* '}' ;

Attributes := '#[' AttributeList? ']' ;
AttributeList := Attribute (',' Attribute)* ','? ;
Attribute := Ident ('(' ArgList? ')')? ;
ArgList := Expression (',' Expression)* ','? ;

Expression := TernaryExpression ;
TernaryExpression := PrattExpression ('if' PrattExpression ('else' Expression)?)? ;

PrattExpression := Primary
                |  '(' Expression ')'
                |  'buffer' PrattExpression
                |  'not' PrattExpression
                |  PrattExpression '[' Expression ']'          (* index, postfix *)
                |  PrattExpression '..' PrattExpression         (* concat *)
                |  PrattExpression '||' PrattExpression         (* alias *)
                |  PrattExpression '+'  PrattExpression
                |  PrattExpression '-'  PrattExpression
                |  PrattExpression '*'  PrattExpression
                |  PrattExpression '/'  PrattExpression
                |  PrattExpression '%'  PrattExpression
                |  PrattExpression 'and' PrattExpression
                |  PrattExpression 'or'  PrattExpression
                |  PrattExpression 'xor' PrattExpression
                |  PrattExpression '=='  PrattExpression
                |  PrattExpression '!='  PrattExpression
                |  PrattExpression ':'   PrattExpression        (* range *)
                |  PrattExpression 'as' GeneralType             (* cast, postfix *)
                ;

Primary := Ident
        |  Number
        |  BitString
        |  STRING
        |  '*'
        ;

SynthType := BaseSynthType
          |  VectorType(BaseSynthType)
          |  ArrayType(SynthType)
          ;

GeneralType := BaseType
            |  VectorType(BaseType)
            |  ArrayType(GeneralType)
            ;

VectorType(T) := T '[' Expression ']' ;
ArrayType(T) := '[' T ';' Expression ']' ;

BaseSynthType := 'bit' ;
BaseType := 'number' | 'range' | BaseSynthType ;

Direction := 'in' | 'out' | 'inout' ;

Path := Ident ('.' Ident)* ;
Ident := IDENT ;

Number := DECIMAL_NUMBER ;
BitString := BINARY_STRING | OCTAL_STRING | HEX_STRING ;

(* IDENT         := [a-zA-Z_][a-zA-Z0-9_]* *)
(* DECIMAL_NUMBER:= [+-]?[0-9]+ *)
(* BINARY_STRING := b'[01xX_]+' *)
(* OCTAL_STRING  := o'[0-7xX_]+' *)
(* HEX_STRING    := x'[0-9a-fA-FxX_]+' *)
(* STRING        := "([^"\\]|\\.)*")
(* Comments: '//' to end of line, and nested '/* ... */' block comments. *)
(* Whitespace is insignificant. *)
```
