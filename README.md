# luau_lines_summary
(poorly) counts how many lines of Luau code a folder or file contains

this is my first project in Rust outside of tutorials and the guidebook, I would absolutely not encourage anyone to use this, this is more for safe-keeping

## building
clone the project, cd into it, `cargo build`, cd to the executable, and append a file or directory path after the executable name, so for me at least;

`luau_summary C:\path\to\stuff\to\count`

because who needs parameter names or whatever

## limitations
this hunk of junk won't count multi-line comments as being comments, they'll show up as code lines instead

on the plus side it does give you an overview on all your `-- TODO:`'s. at least, as long as they're typed exactly as `TODO:`. sorry to all the `:` haters

## license
i got no clue man just have it, it's under the [Unlicense](https://unlicense.org/) thing, here:

This is free and unencumbered software released into the public domain.

Anyone is free to copy, modify, publish, use, compile, sell, or
distribute this software, either in source code form or as a compiled
binary, for any purpose, commercial or non-commercial, and by any
means.

In jurisdictions that recognize copyright laws, the author or authors
of this software dedicate any and all copyright interest in the
software to the public domain. We make this dedication for the benefit
of the public at large and to the detriment of our heirs and
successors. We intend this dedication to be an overt act of
relinquishment in perpetuity of all present and future rights to this
software under copyright law.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR ANY CLAIM, DAMAGES OR
OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
OTHER DEALINGS IN THE SOFTWARE.