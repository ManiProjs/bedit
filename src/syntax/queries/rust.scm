; Keywords
[
  "fn"
  "let"
  "pub"
  "struct"
  "impl"
  "trait"
  "enum"
  "use"
  "mod"
  "match"
  "if"
  "else"
  "for"
  "while"
  "return"
] @keyword


; Functions
(function_item
  name: (identifier) @function)


; Types
(type_identifier) @type


; Strings
(string_literal) @string


; Comments
(line_comment) @comment


; Numbers
(integer_literal) @number
(float_literal) @number