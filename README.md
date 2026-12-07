# Refactoring: Study guide

Independent companion to Martin Fowler, *Refactoring: Improving the Design of Existing Code*, second edition (Addison-Wesley Professional; released 2018, copyright 2019; print ISBN 9780134757599). This guide follows the [Pearson second-edition contents](https://www.pearson.de/media/muster/toc/toc_9780134757698.pdf): 12 chapters and 61 printed catalog entries, not the 1999 edition. Headings in Chapters 1–5 are original paraphrases in printed order, with guide-specific numbering. Chapters 6–12 use the standard technique names. See [Fowler’s edition-change map](https://martinfowler.com/articles/refactoring-2nd-changes.html) for differences and [the author’s catalog](https://refactoring.com/catalog/) as a supplemental reference.

Start `python3 -m http.server 8000` from this directory, then open the [searchable reader](http://localhost:8000/) or use the direct Markdown links below.

Run `sh labs/check.sh` for the [paired Python and Rust lab](labs/README.md). It demonstrates why the contract for an observable output should be pinned down before moving code. The examples and practice checks are original and do not reproduce the author's text, code or figures.

## Chapters

- [1. Refactoring: A First Example](chapters/ch-01.md)
- [2. Principles in Refactoring](chapters/ch-02.md)
- [3. Bad Smells in Code](chapters/ch-03.md)
- [4. Building Tests](chapters/ch-04.md)
- [5. Introducing the Catalog](chapters/ch-05.md)
- [6. A First Set of Refactorings](chapters/ch-06.md)
- [7. Encapsulation](chapters/ch-07.md)
- [8. Moving Features](chapters/ch-08.md)
- [9. Organizing Data](chapters/ch-09.md)
- [10. Simplifying Conditional Logic](chapters/ch-10.md)
- [11. Refactoring APIs](chapters/ch-11.md)
- [12. Dealing with Inheritance](chapters/ch-12.md)
