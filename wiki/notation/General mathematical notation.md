---
type: notation
summary: Symbols and spellings of general mathematics that every page uses in the same way.
---

## Sets and constants

- $\mathbb{R}$ — the real numbers. $\mathbb{R}^d$ is the space of column vectors with $d$ entries, and $\mathbb{R}^{n \times d}$ the space of matrices with $n$ rows and $d$ columns.
- $\mathbb{N}$ — the positive integers.
- $\mathbb{S}^{d-1}$ — the unit sphere in $\mathbb{R}^d$; $\mathbb{S}^{d-1}(\sqrt{d})$ is the sphere of radius $\sqrt{d}$.
- $\pi$ — the ratio of the circumference of a circle to its diameter.
- $\mathrm{e}$ — the base of the natural logarithm. It is upright, and $\mathrm{e}^{x}$ is also written $\exp(x)$.
- $\mathrm{i}$ — the imaginary unit. It is upright; the italic letter is an index.
- $\mathrm{d}$ — the differential, as in $\int f(x) \, \mathrm{d}x$ and $\mathrm{d}\theta_t / \mathrm{d}t$. It is upright; the italic letter is the input dimension.

## Indices

- $i$ — an index over the training examples, from $1$ to $n$, unless the text gives it another range.
- $j$ — an index over units, features or coordinates.
- $k$ — a further index, or a count; the text says what it runs over.

The layer index $l$ and the time $t$ are declared with the model and with training. Counting starts at one. The index zero is kept for what comes before: $m_0$ is the size of the input and $\theta_0$ the initialization.

## Probability

- $\mathbb{E}$ — expectation. A subscript names what is averaged over, and a bar conditions, as in $\mathbb{E}[y \mid x]$.
- $\mathbb{P}$ — the probability of an event.
- $\operatorname{Var}$ — the variance of a random variable.
- $\operatorname{Cov}$ — the covariance matrix of a random vector.
- $\mathcal{N}$ — the normal distribution: $\mathcal{N}(0, I_d)$ is the standard normal distribution on $\mathbb{R}^d$.
- $\operatorname{Unif}$ — the uniform distribution on a set.
- $\operatorname{KL}$ — the Kullback–Leibler divergence of one distribution from another.

## Linear algebra

- $I$ — the identity matrix; $I_d$ when its size needs saying.
- $\operatorname{tr}$ — the trace of a matrix.
- $\operatorname{rank}$ — the rank of a matrix.
- $\operatorname{diag}$ — the diagonal matrix with the given entries on its diagonal.
- $\lambda_{\max}$ — the largest eigenvalue of a symmetric matrix, as in $\lambda_{\max}(H)$.
- $\lambda_{\min}$ — the smallest eigenvalue of a symmetric matrix.

## Norms

The norm $\lVert \cdot \rVert$ is the Euclidean norm of a vector and the operator norm of a matrix. Any other norm is named by a subscript.

- $\ell_2$ — the Euclidean norm, as in $\ell_2$ regularization: $\lVert x \rVert^2 = x^\top x$.
- $\ell_1$ — the norm that adds up absolute values, $\lVert x \rVert_1$.
- $\ell_\infty$ — the norm that takes the largest absolute value, $\lVert x \rVert_\infty$.
- $L_2$ — the norm of a function under the distribution of the inputs: $\lVert f \rVert_{L_2}^2 = \mathbb{E}\, f(x)^2$.

## Orders of growth

- $O$ — at most of this order: $O(n)$ stands for a quantity that is at most a constant times $n$ in the limit considered.
- $o$ — of smaller order: $o(n)$ stands for a quantity whose ratio to $n$ tends to zero.
- $\Omega$ — at least of this order: $\Omega(n)$ stands for a quantity that is at least a positive constant times $n$.
- $\tilde O$ — as $O$, up to factors that are logarithmic in the quantities involved.

Two quantities of the same order are joined by `\asymp`, and an inequality that holds up to a constant factor is written `\lesssim` or `\gtrsim`. The letter $\Theta$ is not used for an order of growth, because it is the neural tangent kernel.

## Spellings

Where LaTeX offers several ways to write the same thing, the wiki uses one.

- `^T` → `^\top` — the transpose.
- `\intercal` → `\top` — the transpose.
- `^*` → `^\star` — an optimum, or the truth.
- `_*` → `_\star` — the same star below the line as above it.
- `\epsilon` → `\varepsilon`
- `\phi` → `\varphi`
- `\|` → `\lVert` and `\rVert` — norms.
- `||` → `\lVert` and `\rVert` — norms.
- `\R` → `\mathbb{R}` — the reals.
- `\mathrm{E}` → `\mathbb{E}` — expectation.
- `\mathbf{E}` → `\mathbb{E}` — expectation.
- `\Pr` → `\mathbb{P}` — probability.
- `\mathbb{1}` → `\mathbf{1}` — the indicator of an event.
- `\mathcal{O}` → `O` — orders of growth.
- `\ln` → `\log` — the natural logarithm.
- `e^` → `\exp` — the exponential; the constant itself is the upright `\mathrm{e}`.
- `\argmin` → `\arg\min` — standard LaTeX has no such command.
- `\argmax` → `\arg\max` — standard LaTeX has no such command.
- `\triangleq` → `:=` — a definition.
- `\coloneqq` → `:=` — a definition.
- `\leqslant` → `\le`
- `\geqslant` → `\ge`
- `\rightarrow` → `\to`
