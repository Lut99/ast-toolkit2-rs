A procedural macro for automatically deriving the `Node`-trait.

# Usage
There is three flavours to deriving your type, configurable using attributes.

## Nonterminals
Nonterminals are branches in your tree. Derive them using the `#[node(nonterm)]`-attribute.

## Literals
Literals are leaves in your tree that do not parse a static piece of text, but rather a value.
Derive them using the `#[node(lit = "...")]`-attribute, where `...` is a regular expression
defining the syntax of values parsed.

## Terminals
Terminals are leaves in your tree that parse static pieces of text. Derive them using the
`#[node(term = "...")]` attribute, where `...` is the text to parse.

# Examples
All of them together:
```ignore
use ast_toolkit2::tree::Node;

#[derive(Node)]
#[node(nonterm)]
struct Sentence(LitInt, Dot);

#[derive(Node)]
#[node(lit = "^[0-9]+")]
struct LitInt;

#[derive(Node)]
#[node(term = ".")]
struct Dot;


fn assert_node<T: Node>() {}

assert_node::<Sentence>();
assert_node::<LitInt>();
assert_node::<Dot>();
```

# A note on generics
All generic types of your struct will require `Located` to have `Node` implemented, as `Node`
itself doesn't require all fields to be `Node`. However, since it is a subtrait of `Located`, it
mirrors its generic requirements.
