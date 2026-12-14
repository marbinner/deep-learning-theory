---
type: definition
kind: quantity
summary: "The average of the exponential of the inner product over two independent draws from a distribution of tokens, the energy that the self-attention flow increases."
source: "[[geshkovski2025mathematical]]"
locator: "Eq. (3.5)"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **interaction energy of a token configuration** is the functional of a probability measure $\mu$ on the unit sphere

$$\mathsf{E}_{\beta}[\mu] = \frac{1}{2\beta} \iint \exp\bigl(\beta \langle x, x' \rangle\bigr) \, \mathrm{d}\mu(x) \, \mathrm{d}\mu(x'),$$

where $\beta > 0$ is the inverse temperature. For $N$ tokens it is the functional of their positions,

$$\mathsf{E}_{\beta}(x_1, \dots, x_N) = \frac{1}{2\beta N^2} \sum_{i=1}^{N} \sum_{j=1}^{N} \exp\bigl(\beta \langle x_i, x_j \rangle\bigr),$$

which is the value at the empirical measure of the tokens.

> [!notation]
> - $\mu$ — a probability measure on the unit sphere: a distribution of tokens.
> - $\mathsf{E}_{\beta}$ — the interaction energy at inverse temperature $\beta$.
> - $\beta$ — the inverse temperature of the self-attention: the scale of the inner products in the softmax weights.
> - $N$ — the number of tokens, the particles of the flow. The source writes `n`, which this wiki reserves for the number of training examples.

```quote
One can naturally ask whether the evolution in (3.4) admits some quantities which are monotonic when evaluated along the flow. As it turns out, the interaction energy

(3.5)

$$\mathsf{E}_{\beta}[\mu]=\frac{1}{2\beta}\iint e^{\beta\langle x,x^{\prime}\rangle}\,\mathrm{d}\mu(x)\,\mathrm{d}\mu(x^{\prime})$$

is one such quantity. Indeed,
```

## Remarks

- The energy is largest when the tokens coincide: each term of the double sum is at most $\exp(\beta)$, with equality when $x = x'$. The source shows that over all probability measures its unique minimizer is the uniform measure and every maximizer is a point mass ([[The interaction energy is largest at a single cluster]]).
- The source's `E_\beta` is this functional. This wiki's own computation, which the source does not give: the double integral over $\mu \otimes \mu$ is already symmetric, so the factor $1/2$ does not symmetrize it; it cancels the factor two that differentiating the quadratic functional produces, so that the first variation of the energy is $\beta^{-1}$ times the convolution $\int \exp(\beta\langle x, y\rangle)\,\mathrm{d}\mu(y)$. The source's Lemma 3.6 states the other half: the spherical gradient of that convolution, projected onto the tangent space of the sphere, is the vector field of the flow, and is the gradient of the first variation of the energy.
