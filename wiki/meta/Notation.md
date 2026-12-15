---
type: meta
summary: How the wiki keeps one notation, where every symbol is declared, and the conventions formulas follow.
---

Papers in this field use many conventions. This wiki uses one. Every symbol in every formula has a declared meaning, and the linter rejects a formula that uses a symbol without one. When a source writes something differently, the page translates it and says so in a remark.

## Symbols of the whole wiki

The symbols on these pages mean the same thing everywhere. No note can give one of them another meaning.

- [[Notation for data and models]] — sizes, data, parameters, layers and kernels.
- [[Notation for losses and risks]] — the loss, the training objective, risks, and the complexity of a function class.
- [[Notation for training]] — the quantities that describe a training run.
- [[General mathematical notation]] — sets, constants, indices, probability, linear algebra, norms, orders of growth, and the spellings the wiki uses.

The *symbol index* in the sidebar puts them in one table, with the number of pages that use each one. The symbols that single notes declare are in a text file that the index links to, by note.

A symbol is wiki-wide only if it has one meaning in nearly all of the literature, or if nearly every page needs it. A letter that the field uses in several ways stays free, and the note that needs it declares it. This is why $\varepsilon$ and $\delta$ are not wiki-wide: one is label noise in statistics and an accuracy in optimization and learning theory, the other is a failure probability, a point mass and a small constant.

Where papers disagree, the choice follows the [Suggested Notation for Machine Learning](https://ctan.org/pkg/mlmath), a proposal whose first version was written by Zhi-Qin John Xu, Tao Luo, Zheng Ma and Yaoyu Zhang. The wiki departs from it in these places:

| The proposal writes | The wiki writes | Why |
|---|---|---|
| $\sigma$ for the activation | $\varphi$ | $\sigma$ is a standard deviation: of the label noise, and with a subscript of weights or biases at initialization. A page on signal propagation needs both. |
| $\mathcal{H}$ for the hypothesis space | $\mathcal{F}$ | $\mathcal{H}$ is the reproducing kernel Hilbert space. |
| $f^*$ for the target | $f^\star$ | One star, above or below the line. |
| $\mathbf{x}$, $\mathbf{W}$ in bold | $x$, $W$ | Bold adds nothing that the declaration does not say, and is easy to forget. |
| $W^{[l]}$, counted from $0$ | $W^{(l)}$, counted from $1$ | Layer $l$ then has weights $W^{(l)}$ and width $m_l$, and the index $0$ is the input. |
| $B$ for a batch and $\lvert B \rvert$ for its size | $B$ for the size | The size is what formulas need. |

## Symbols of one note

A symbol that is not wiki-wide is declared in the note that introduces it, in a notation block:

```markdown
> [!notation]
> - $r$ — the signal strength: the norm $\lVert \beta \rVert$ of the coefficient vector.
> - $\psi_1$ — the limit of $m/d$.
```

Each entry is one line: the symbol as a formula, a long dash, and what it stands for. The formula may show the symbol in use, as in `$f(x; \theta)$` or `$W^{(l)}$`; the entry declares the first symbol in it. Give each symbol an entry of its own, so that its meaning can be read alone. An entry may list several symbols, as in `$\mu_0$, $\mu_1$ — ...`, only when one sentence is the meaning of each.

A declaration reaches further than its own note. A note may use, without declaring them again, the symbols declared by the statements it embeds and by the statements it depends on (`assumes`, `uses`, `proof-uses`, and the links in its statement), and by everything those depend on in turn. So a symbol is declared once, in the definition or assumption that introduces it, and the theorems and articles built on that note inherit it. The definition of a concept is therefore also where its symbols are fixed: to write about the concept, depend on its definition and use its letters.

A note's own declarations come first: a symbol it declares has that meaning in its own text, whatever the notes in its reach say. If the text of a page uses a symbol that it does not declare and that two notes in its reach give different meanings, the reader cannot tell which is meant, and the linter warns: declare in the note which one it means, or rename one of them. An embedded statement is shown with the meanings of its own reach, so two statements that give a letter different meanings can stand on one page as long as the page's own text does not use the letter. Two notes that do not build on each other may declare the same symbol in the same words, as two results do that each call $\varepsilon$ the label noise.

## How a formula is read

- **Letters are symbols.** Latin and Greek letters, letters in another alphabet such as `\mathbb{R}` or `\mathcal{L}`, and upright names such as `\operatorname{tr}` or `\mathrm{SNR}` each need a declaration. Operators, relations, delimiters and text inside `\text{...}` do not.
- **A subscript is an index** unless the symbol was declared with it. `$w_j$` is the symbol $w$ with the index $j$. `$\psi_1$` and `$\lambda_{\max}$` are symbols of their own because they were declared as such; only a fixed label (a digit, `\star`, `\max`, `\infty`, an upright word) can be part of a name.
- **An accent marks a variant.** $\hat\beta$ is an estimate of $\beta$ computed from data, and a bar marks an average. An accented letter needs no declaration when the letter under it has one, but it can be given its own, as $\hat R$ and the minimum-norm estimator are.
- **A star above the letter** works in the same way: $\theta^\star$ needs no declaration when $\theta$ has one, and $f^\star$ has its own.
- **Other superscripts and primes** are never part of a name: $W^{(l)}$ is the symbol $W$, and $x'$ is the symbol $x$.

## Conventions

These rules say how to write what the registry does not list.

### Typefaces

- Scalars, vectors and functions are lower-case italic letters. Vectors are columns and are not set in bold.
- Matrices are upper-case italic letters.
- Sets, spaces, function classes and distributions are calligraphic: $\mathcal{X}$, $\mathcal{H}$, $\mathcal{F}$, $\mathcal{D}$.
- Number sets, expectation and probability are blackboard bold: $\mathbb{R}$, $\mathbb{E}$, $\mathbb{P}$.
- An operator with a name is upright and written with `\operatorname`, as in $\operatorname{tr}$ and $\operatorname{Var}$. A quantity with a name is upright and written with `\mathrm`, as in $\mathrm{SNR}$. `\text{...}` is for words, never for a quantity.
- The constants $\mathrm{e}$ and $\mathrm{i}$ and the differential $\mathrm{d}$ are upright. This keeps them apart from the index $i$ and the dimension $d$. For the exponential, $\exp(x)$ is usually clearer.

### Marks on a symbol

| Written | Meaning | Example |
|---|---|---|
| `\hat{a}` | computed from the training sample, or from a network of finite size: the empirical counterpart of $a$ | $\hat R$, $\hat\beta$, $\hat y$, $\hat\Theta$ |
| `a^\star` | the best or the true value of $a$ | $f^\star$, $\theta^\star$ |
| `\bar{a}` | an average of $a$ | $\bar R$ |
| `\tilde{a}` | a changed version of $a$, which the note declares | |
| `a'` | a second object of the same kind | $x'$ |
| `a_0` | $a$ at initialization | $\theta_0$ |
| `a_t` | $a$ at time $t$ | $\theta_t$, $\hat\Theta_t$ |
| `a_i` | $a$ for training example $i$ | $x_i$, $y_i$ |
| `a_j` | entry $j$ of $a$, or $a$ for unit $j$ | $w_j$ |
| `a^{(l)}` | $a$ in layer $l$ | $W^{(l)}$, $b^{(l)}$ |
| `\dot{a}` | the derivative of $a$ with respect to time | $\dot\theta_t$ |

Examples, units and time go below the symbol and the layer goes above it, so one symbol can carry all of them: $W^{(l)}_t$ is the weight matrix of layer $l$ at time $t$.

### Operations

- The transpose is `^\top`, the inverse `^{-1}` and the pseudoinverse `^{+}`.
- The inner product of two vectors is $x^\top x'$. For functions it is $\langle f, g \rangle$ with the space as a subscript.
- $\lVert \cdot \rVert$ is the Euclidean norm of a vector and the operator norm of a matrix. Other norms take a subscript: $\lVert x \rVert_1$, $\lVert x \rVert_\infty$, $\lVert W \rVert_{\mathrm{F}}$ for the Frobenius norm, $\lVert f \rVert_{\mathcal{H}}$ and $\lVert f \rVert_{L_2}$ for functions.
- The gradient is $\nabla_\theta$, a column vector, with the variable as a subscript. The Hessian is $\nabla_\theta^2$. A derivative with respect to time is $\mathrm{d}/\mathrm{d}t$ or a dot.
- A definition inside a formula uses `:=`.
- The indicator of an event is $\mathbf{1}\{\cdot\}$, and $[n]$ is the set $\{1, \dots, n\}$.
- $\log$ is the natural logarithm.
- $x \sim \mathcal{D}$ says that $x$ is drawn from $\mathcal{D}$. A conditional expectation or probability separates with `\mid`.
- Orders of growth are $O$, $o$, $\Omega$ and $\tilde O$; `\asymp` joins two quantities of the same order, and `\lesssim` is an inequality up to a constant factor. $\Theta$ is the neural tangent kernel and nothing else.

### Sizes

- The four sizes are $n$ training examples, input dimension $d$, $p$ parameters and width $m$. In linear regression on the raw inputs $p = d$, and the page uses $p$. In a model that is linear in $m$ features, such as random features, the number of trained parameters is $m$, and the page uses $m$.
- A network has $L$ layers. Layer $l$ has $m_l$ units, weights $W^{(l)}$ and biases $b^{(l)}$, and $m_0 = d$.

### Spellings

The unwanted spellings, with their replacements, are listed in [[General mathematical notation]]. The linter enforces them.

## Choosing a symbol for a note

1. If the quantity is in the registry, use its symbol.
2. If a note you build on declares it, depend on that note and use its symbol.
3. Otherwise use the letter that the literature on the topic uses most, unless it is wiki-wide. Look in the text file of the symbol index for what other notes call similar things, and prefer their letter.
4. If the source's letter is taken, pick another and say in a remark what the source writes. Quote the source's symbol as code, `` `N` ``, and not as a formula: it is not a symbol of the wiki, and the linter would ask for its meaning.

## Adding a wiki-wide symbol

Add a line to the right notation note, in the same form as an entry of a notation block. Do this only for a symbol that should keep one meaning on every page: each one takes a letter away from all other uses. A new spelling rule is a line of the form `` - `unwanted` → `wanted` — reason. `` in the same notes.
