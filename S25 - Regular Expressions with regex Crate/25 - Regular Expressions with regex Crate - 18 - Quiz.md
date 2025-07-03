What terminology does the `regex` crate use to refer to the string that the pattern is searched within?

Minefield
Bullseye
Target
! Haystack

---

What does the symbol `\d+` match?

Exactly 1 digit
! One or more digits
A decimal number  
The letter `d` one or more times in a row

---

Which regex matches an email like `user@example.com`?

`\w{3}@\w+\.\w+`
`\w@\w+\.\w+`
`user@\w+`
! `\w+@\w+\.\w+`

---

What does the `\b` character signify?

A non-word character
The letter `b` in either uppercase or lowercase
The letter `b` in lowercase
! A word boundary

---

Which regular expression matches both "cat" and "bat"?

`(\c\b)at`
! `[cb]at`
`(cb)at`
`cat^bat`

---

What does "greedy" search refer to?

Performing the search in the most financially expensive way
Performing the search in the least financially expensive way
! Matching as many characters as possible
Matching as few characters as possible

---

What method returns an iterator of all matches of the regular expression in the haystack?

`find`
! `find_iter`
`captures`

---

What metacharacter matches any character whatsoever (excluding newlines)?

`\.`
! `.`
`\b`
`\c`
`\w

---

What syntax creates a named capture group for 1 or more word characters?

`(?name\w)`
`(<name>\w+)`
! `(?<name>\w+)`
`(?<name>\w{1})`

---

What will `\s{2,}` match?

Exactly 2 whitespaces but no more.
! At least 2 whitespaces.
Exactly two `s` characters in a row (but no more).
A two-character word.

---

What symbol declares OR logic within parentheses?

`?`
`&`
! `|`
`+`

---

What anchor symbol designates the end of a string?

! `$`
`^`
`\e`
`?`
`|`