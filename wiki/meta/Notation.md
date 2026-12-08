---
type: meta
summary: How the wiki keeps one notation, where every symbol is declared, and the conventions formulas follow.
---

Papers in this field use many conventions. This wiki uses one. Every symbol in every formula has a declared meaning, and the linter rejects a formula that uses a symbol without one. When a source writes something differently, the page translates it and says so.

## Symbols of the whole wiki

The symbols on these pages mean the same thing everywhere. No note can give one of them another meaning.

- [[Notation for data and models]] — sizes, data, parameters and the model.
- [[Notation for training]] — losses, risks and training runs.
- [[Notation for high-dimensional limits and kernels]] — proportional limits, label noise and kernels.
- [[General mathematical notation]] — sets, probability, linear algebra, indices, and the spellings the wiki uses.

The *symbol index* in the sidebar puts them in one table, together with the symbols that single notes declare and the pages that use each one.

## Symbols of one note

A symbol that is not wiki-wide is declared in the note that introduces it, in a notation block:

```markdown
> [!notation]
> - $r$ — the signal strength: the norm $\lVert \beta \rVert$ of the coefficient vector.
> - $\psi_1$, $\psi_2$ — the limits of $N/d$ and of $n/d$.
```

Each entry is one line: the symbol as a formula, a long dash, and what it stands for. The formula may show the symbol in use, as in `$f(x; \theta)$` or `$X \in \mathbb{R}^{n \times d}$`; the entry declares the first symbol in it.

A declaration reaches further than its own note. A note may use, without declaring them again, the symbols declared by the statements it embeds and by the statements it depends on (`assumes`, `uses`, `proof-uses`, and the links in its statement), and by everything those depend on in turn. So a symbol is declared once, in the definition or assumption that introduces it, and the theorems and articles built on that note inherit it.

If two notes in reach of a page give the same symbol different meanings, the linter warns, and one of them should be renamed.

## How a formula is read

- **Letters are symbols.** Latin and Greek letters, letters in another alphabet such as `\mathbb{R}` or `\mathcal{L}`, and upright names such as `\operatorname{tr}` or `\mathrm{SNR}` each need a declaration. Operators, relations, delimiters and text inside `\text{...}` do not.
- **A subscript is an index** unless the symbol was declared with it. `$W_l$` is the symbol $W$ with the index $l$. `$\psi_1$` is a symbol of its own because it was declared as one; only a fixed label (a digit, `\star`, `\max`, an upright word) can be part of a name.
- **An accent marks a variant.** $\hat\beta$ is an estimate of $\beta$ computed from data, and a bar marks an average. An accented letter needs no declaration when the letter under it has one, but it can be given its own, as the minimum-norm estimator is.
- **Superscripts and primes** are never part of a name.

## Conventions

- Vectors are columns and are not set in bold. The transpose is `^\top`.
- $\lVert \cdot \rVert$ is the Euclidean norm of a vector and the operator norm of a matrix, unless another norm is indicated.
- The number of parameters is $p$ and the input dimension is $d$. In linear regression on the raw inputs the two are equal and the page uses $p$.
- The unwanted spellings, with their replacements, are listed in [[General mathematical notation]]. The linter enforces them.

## Adding a wiki-wide symbol

Add a line to the right notation note, in the same form as an entry of a notation block. Do this only for a symbol that should keep one meaning on every page: each one takes a letter away from all other uses. A new spelling rule is a line of the form `` - `unwanted` → `wanted` — reason. `` in the same notes.
