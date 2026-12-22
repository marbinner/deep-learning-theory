---
type: result
kind: theorem
summary: A two-layer network approximates a multiscale single-index target to a small error only if its width exceeds a power of the patch size that grows as the error falls, under conditions on the Hermite expansion of the target.
rigor: proved
provenance: published
source: "[[bruna2026multiscale]]"
locator: "Theorem 4.18 and Corollary 4.20"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Multiscale single-index model (definition)]]", "[[Planted filters of a multiscale single-index model uniform on the sphere]]", "[[Information exponent one at every level of a multiscale single-index model]]", "[[Slow Hermite tail without cancellation in a multiscale single-index model]]", "[[Two-layer network (definition)]]", "[[Dimension tending to infinity]]"]
independent-of: [initialization, objective, algorithm]
quantity: ["[[Approximation error (definition)]]"]
models: ["[[Multiscale single-index model]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Role of depth in feature learning]]", "[[Depth separation]]"]
review: draft
---

Let $f^\star$ be a [[Multiscale single-index model (definition)|multiscale single-index model]] with a fixed number $L \ge 2$ of levels and patch size $s$, with [[Planted filters of a multiscale single-index model uniform on the sphere|planted filters drawn uniformly from the sphere]], and let the input $x \in \mathbb{R}^d$, $d = s^L$, be [[Isotropic Gaussian covariates|standard Gaussian]]. The activation of the target is Lipschitz, and its derivatives exist and grow at most polynomially, up to an order that depends on $L$ and on the Hermite degrees that the proof uses. Let $g$ range over all two-layer networks of width $m$ on the whole input,

$$g(x) = \sum_{j=1}^{m} a_j\, \tilde\varphi\bigl(w_j^\top x + b_j\bigr),$$

with any measurable activation $\tilde\varphi$ and no bound on the weights and biases. Suppose the target satisfies [[Slow Hermite tail without cancellation in a multiscale single-index model|the two conditions on its Hermite expansion]], and let $r$ be the exponent of its tail. Then there is a constant $c' > 0$ such that for every small enough fixed $\varepsilon > 0$ and all large enough $s$, with high probability over the planted filters,

$$m \le s^{\,c' \varepsilon^{-1/r}} \quad \Longrightarrow \quad \inf_{g} \mathbb{E}_x\bigl[(f^\star(x) - g(x))^2\bigr] \ge \varepsilon .$$

The width that a two-layer network needs is therefore larger than a power of the patch size whose exponent grows without bound as the error falls. The target itself is computed by a convolutional network with $L$ layers and $Ls$ weights.

> [!notation]
> - $g$ — a two-layer network of width $m$ on the whole input.
> - $\tilde\varphi$ — the activation of the two-layer network, any measurable function.
> - $a_j$ — the output weight of unit $j$.
> - $\varepsilon$ — the squared error of the approximation, averaged over the Gaussian inputs.
> - $c'$ — a constant that depends on neither $\varepsilon$ nor $s$.

```quote
If the slow-tail condition (144) holds and the top-plateau non-cancellation is quantitatively uniform over the orders $\{J_{\epsilon},L_{\epsilon}\}$ needed to capture an $\epsilon$-tail, then there exists a constant $C_{\rm sep}>0$, independent of $\epsilon$ and $d$, such that

$$M\leq d^{C_{\rm sep}\epsilon^{-1/p}}\quad\Longrightarrow\quad\inf_{V\in\mathcal{N}_{M}(\varrho)}\|f_{\theta}-V\|_{L^{2}(\gamma_{D})}^{2}\geq\epsilon.$$ (146)

[...]

We emphasize that this approximation lower bound holds for fixed error $\epsilon>0$ and in the high-dimensional regime $d\to\infty$.
```

## Proof

The source proves the bound in Section 4.7. A unit of a two-layer network is a function of one projection of the input, so the coefficients of degree $J$ in its Hermite expansion form an array of rank one, and those of the whole network an array of rank at most $m$ (Lemma 4.14). The array of the target has, at degree $J$, about $s^{(L-1)\lfloor J/2 \rfloor}$ singular values of comparable size when it is unfolded into a matrix with two halves, by the first condition. An array of rank $m$ far below that number misses a constant part of the energy of degree $J$ (Lemma 4.16). Summing over the degrees from $J$ on gives an error of at least a constant times the tail energy for every width below $c\, s^{(L-1)\lfloor J/2 \rfloor}$ (Theorem 4.18). The slow tail lets $J$ grow as $\varepsilon^{-1/r}$ before that energy falls below $\varepsilon$, which gives the statement (Corollary 4.20).

## Remarks

- **It is about approximation.** The bound holds for every two-layer network of that width, however its weights were found. It does not say how many samples a two-layer network needs, and nothing in the source is proved about training one.
- **It is conditional.** The conditions on the Hermite expansion are assumptions on the target. The source describes the first one as a finite number of algebraic conditions on the activation for each fixed range of degrees, and does not check it for a named activation.
- **The gap is a power, not an exponential.** For each fixed error the bound on the width is a power of the patch size, and so of the input dimension. The source points out that the regime in which the error falls with the dimension is not covered.
- The two-layer networks of the bound read the whole input. A shallow network that shares filters across patches is not in the class.
- The source writes the width as `M`, the patch size as `d`, the number of levels as `K` and the exponent of the tail as `p`.
