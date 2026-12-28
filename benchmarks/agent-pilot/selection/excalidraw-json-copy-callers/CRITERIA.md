# Criteria for a caller search in TypeScript

Written before any function of the repository was listed or read. TokenSave was not run on the repository.

Repository: excalidraw/excalidraw, tag v0.18.1, commit a2ec2889babf7d2295469c6d90ebe77fae57df84, MIT.
Reason: a well-known application with 504 .ts and .tsx files that consists mostly of plain exported functions, and
whose tsconfig.json resolves all packages of the workspace without a build.

## Files
- Source: tracked .ts and .tsx files, without .d.ts.
- Test code: a path with a directory named test, tests, __tests__, __mocks__ or fixtures, or a file name with .test. or
  .spec., or setupTests.ts, vitest.*. Everything else is non-test code, also examples/ and dev-docs/.

## Callers
- A caller is the top-level declaration of its file that contains the call: a function, or a variable whose initializer
  contains the call, for example an arrow function or an object with callbacks. In a class it is the member (method,
  accessor, constructor or property) of the top-level class that contains the call. Calls in inner functions, arrow
  functions and callbacks count for that declaration. Entry: path::name. Several calls in one declaration are one entry.
- Imports, re-exports, type references and comments are not calls. A call through a re-export or a renamed import counts.

## Candidates, by the TypeScript language service
A function is a candidate if all of these are true:
1. It is declared at the top level of a non-test source file, as `export function` or as `export const` with an arrow
   function or a function expression, and has exactly one declaration (no overloads or merged declarations).
2. Its name does not start with an upper-case letter (React components are used in JSX, not called).
3. Non-test code calls it directly from 6 to 15 distinct callers in at least 4 files.
4. Every reference in non-test code is its declaration, an import or export specifier, or the called expression of a
   direct call. A function that is also passed or stored as a value is excluded, because it could be called dynamically.
5. It does not call itself.
6. Every call is inside a function: no call runs while a module is loaded, and no call is outside a named declaration.
7. No two callers of the function have the same entry (such as two classes with a method of the same name in one file).

## Draw
Seed: the text "107". Sort the candidates by the hexadecimal SHA-256 of "107:<path>::<name>". The first usable one is the task.
A drawn function is rejected only for one of these reasons, which must be recorded:
- R1: its behavior cannot be described in at most four sentences without its name so that exactly one function fits.
- R2: another function in the repository does the same (a copy or a pure wrapper), so the question has two right answers.
- R3: the second, independent proof does not confirm its callers, and the cause is not an error of a proof script.
A similar neighbour, an expected easy or hard search, or few words in common with the prompt is no reason.

## Similar neighbours (only recorded)
Split names into lower-case words at camelCase borders and digits. A neighbour is another function declared at the top
level of a non-test file (exported or not) whose set of words has a Jaccard similarity of at least 0.5 with the
function's, or contains all of its words. Record name and path.
