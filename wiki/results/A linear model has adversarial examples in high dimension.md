---
type: result
summary: "A linear model with an input of sufficient dimensionality has adversarial examples: many small perturbations aligned with its weight vector add up to one large change of the output."
rigor: heuristic
provenance: published
source: "[[goodfellow2015explaining]]"
locator: "Section 3"
assumes: ["[[Linear predictor]]", "[[Inputs in the unit box]]"]
independent-of: [target, initialization, objective, algorithm, regime]
about: ["[[Adversarial examples]]"]
review: draft
---

Let $f(x) = w^\top x$ be a [[Linear predictor|linear predictor]] on inputs $x \in \mathbb{R}^d$, and let the perturbation be bounded by $\lVert \delta \rVert_\infty \le \varepsilon$. The change of the output under the perturbation is $\delta \mapsto w^\top \delta$, and it is maximized over the ball by $\delta = \varepsilon \, \mathrm{sign}(w)$, which grows the output by $\varepsilon \lVert w \rVert_1$: the sum of the absolute weights times $\varepsilon$. When the average magnitude of the weights is $a$, this is $\varepsilon a d$, which grows linearly in the dimension $d$ while $\varepsilon$ does not. So for high-dimensional inputs, many infinitesimal changes to the input add up to one large change to the output, and a linear model with well-separated classes has adversarial examples: the paper calls this accidental steganography, the model attending to the signal that aligns with its weights.

> [!notation]
> - $\delta$ — the perturbation added to the input $x$ to make the adversarial example.
> - $\varepsilon$ — the radius of the perturbation set $\mathcal{S}$: the maximum change allowed to the input.
> - $\mathcal{S}$ — the set of allowed perturbations around an input: the norm ball of radius $\varepsilon$ around $x$ that the adversary may move the input in, written $x + \mathcal{S}$ for the ball itself.
> - $\mathrm{sign}$ — the sign function, applied to a vector coordinate by coordinate: $+1$ for a positive entry, $-1$ for a negative one.
> - $a$ — the average magnitude of the entries of the weight vector.

```quote
The adversarial perturbation causes the activation to grow by ${\bm{w}}^{\top}{\bm{\eta}}$.We can maximize this increase subject to the max norm constraint on ${\bm{\eta}}$ by assigning $\eta=\text{sign}({\bm{w}})$. If ${\bm{w}}$ has $n$ dimensions and the average magnitude of an element of the weight vector is $m$, then the activation will grow by ${\epsilon}mn$. Since $||\eta||_{\infty}$ does not grow with the dimensionality of the problem but the change in activation caused by perturbation by $\eta$ can grow linearly with $n$, then for high dimensional problems, we can make many infinitesimal changes to the input that add up to one large change to the output. [...] This explanation shows that a simple linear model can have adversarial examples if its input has sufficient dimensionality.
```

## Derivation

The output of a linear predictor on $x + \delta$ is $w^\top x + w^\top \delta$. Each term $w_j \delta_j$ is at most $|w_j| \, \lVert \delta \rVert_\infty$ in absolute value, so $|w^\top \delta| \le \lVert w \rVert_1 \, \lVert \delta \rVert_\infty$, and the bound is reached at $\delta = \varepsilon \, \mathrm{sign}(w)$, when every coordinate of $\delta$ is allowed to reach $\pm\varepsilon$. Writing $\lVert w \rVert_1 = a d$ for the average weight magnitude $a$ gives the growth $\varepsilon a d$. The derivation is the source's, in its symbols: it writes the dimension as `n`, the average weight magnitude as `m` and the perturbation as `η`; this page writes $d$, $a$ and $\delta$, and $\varepsilon$ for the radius.

## Remarks

- The argument is about one linear model on one input. It says that a linear classifier can have adversarial examples; it does not say that a trained network does, and the source's extension to networks is the hypothesis of the next section, that networks are too linear to resist linear perturbations.
- The bound $\varepsilon a d$ is an upper bound achieved by one perturbation, not a lower bound on what every perturbation achieves; the source does not claim the maximizer is the only adversarial direction.
- The same computation applied to logistic regression on MNIST is exact, not an approximation: Figure 2 of the source shows that the perturbation $\mathrm{sign}(w)$ of a logistic regression trained on MNIST is the most damaging adversarial example in the $\ell_\infty$ box and is not recognizable to a human as a 3 or a 7.
