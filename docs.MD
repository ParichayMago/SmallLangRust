building tiny language 

x = 10
y = x*2+5
print(y)


Supported features:
integers

variables

supported instructions: +-%@ and =

print



Source code -> Lexeer(Tokens) -> Parser(AST-Tree) -> Interpreter



## Step 1: Tokens

Q) What is a token?

ANS) a token is a meaningful unit of text.
eg: x = 10 + 3

IDENT(X), Equal, Number(10), Plus, Number(3)



- First we need to define the tokens in src/token.rs

We used enums to define every type of tokens in the posssible
so we can interpret the source code in simple text lanuage


## Step 1.2 Defining Lexer Skeleton

- src/lexer.rs




