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
Root := Attributes* Module ;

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

PortStatement := 'port' Direction Ident ':' Type ';' ;

SignalDeclaration := 'signal' Ident ':' Type ';' ;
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

RegisterDeclaration := 'reg' Ident ':' Type ';' ;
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

VariableDeclaration := 'var' Ident ':' Type ';' ;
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

(* Alternatives are listed from tightest to loosest binding. Operators in the same alternative share a precedence. *)
(* Infix operators are left-associative. *)
PrattExpression := Primary
                |  '(' Expression ')'
                |  PrattExpression '[' Expression ']'                     (* index, postfix *)
                |  PrattExpression 'as' Type                              (* cast, postfix *)
                |  ('not' | 'buffer') PrattExpression
                |  PrattExpression ('*' | '/' | '%') PrattExpression
                |  PrattExpression ('+' | '-') PrattExpression
                |  PrattExpression '..' PrattExpression                   (* concat *)
                |  PrattExpression 'and' PrattExpression
                |  PrattExpression 'xor' PrattExpression
                |  PrattExpression 'or' PrattExpression
                |  PrattExpression ('==' | '!=') PrattExpression
                |  PrattExpression '||' PrattExpression                   (* alias *)
                |  PrattExpression ':' PrattExpression                    (* range *)
                ;

Primary := Ident
        |  Number
        |  BitString
        |  STRING
        |  '*'
        ;

Type := BaseType
     |  VectorType
     |  ArrayType
     ;

VectorType := BaseType '[' Expression ']' ;
ArrayType := '[' Type ';' Expression ']' ;

BaseType := 'bit' | 'number' | 'range' | Ident ;

Direction := 'in' | 'out' | 'inout' ;

Path := Ident ('.' Ident)* ;
Ident := IDENT ;

Number := ('+' | '-')? DECIMAL_NUMBER ;
BitString := BINARY_STRING | OCTAL_STRING | HEX_STRING ;

(* IDENT         := [a-zA-Z_][a-zA-Z0-9_]* *)
(* DECIMAL_NUMBER:= [0-9]+ *)
(* BINARY_STRING := b'[01xX_]+' *)
(* OCTAL_STRING  := o'[0-7xX_]+' *)
(* HEX_STRING    := x'[0-9a-fA-FxX_]+' *)
(* STRING        := "([^"\\\n]|\\.)*" *)
(* Comments: '//' to end of line, and nested '/* ... */' block comments. *)
(* Whitespace is insignificant. *)
```
