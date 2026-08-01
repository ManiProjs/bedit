; Keywords
[
  "def"
  "class"
  "return"
  "if"
  "else"
  "elif"
  "for"
  "while"
  "import"
  "from"
  "as"
  "try"
  "except"
  "with"
  "lambda"
  "yield"
] @keyword

(function_definition
  name: (identifier) @function)

(call
  function: (identifier) @function)

(identifier) @variable

; Classes
(class_definition
  name: (identifier) @type)

; Variables
(identifier) @variable

; Strings
(string) @string

; Numbers
(integer) @number
(float) @number

; Comments
(comment) @comment
