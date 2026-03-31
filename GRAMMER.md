program     → statement*
statement   → assignment | print_stmt

assignment  → IDENT "=" expression
print_stmt  → "print" "(" expression ")"

expression  → term (("+" | "-") term)*
term        → factor (("*" | "/") factor)*
factor      → NUMBER | IDENT | "(" expression ")"

factor, term and number, are all expr

term -op- term
2+3*7*4


Terminals -> actual symbols 
Non Terminals -> variables which can be replaced by terminals


x = 10+20
x -> 10 + 20
