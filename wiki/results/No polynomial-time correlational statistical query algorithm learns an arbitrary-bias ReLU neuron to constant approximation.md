---
type: result
summary: "Under Gaussian inputs, some distributions with arbitrarily small optimal ReLU loss force correlational statistical query algorithms with constant-factor approximation to use exponentially many queries or superpolynomially small tolerance."
rigor: proved
kind: theorem
provenance: published
source: "[[guo2024agnostic]]"
locator: "Theorem 1.2"
assumes: ["[[Learning a single neuron (definition)]]", "[[Rectified linear activation of a single neuron]]", "[[Isotropic Gaussian covariates]]", "[[Agnostic labels]]", "[[Squared loss]]", "[[Correlational statistical query algorithm (definition)]]"]
independent-of: [initialization, regime]
about: ["[[Learning a single neuron]]"]
models: ["[[Learning a single neuron]]"]
review: draft
---

Let the input marginal be the standard Gaussian $\mathcal{N}(0, I_d)$ ([[Isotropic Gaussian covariates]]) and let the labels be arbitrary ([[Agnostic labels]]), with the [[Squared loss]] as objective and a single ReLU neuron with arbitrary bias as the model ([[Rectified linear activation of a single neuron]], [[Correlational statistical query algorithm (definition)]]).

There is a function $F(\varepsilon)$ that tends to infinity as $\varepsilon \to 0$ such that, for every $\varepsilon > 0$ and every constant $\alpha \ge 1$, there exists a family of joint distributions of $(x, y)$ with $x \sim \mathcal{N}(0, I_d)$ and optimal ReLU loss $\mathsf{OPT} \le \varepsilon/\alpha$ under which every correlational statistical query algorithm that achieves squared loss at most $\alpha\,\mathsf{OPT} + \varepsilon$ for an arbitrary-bias ReLU neuron must use either at least $2^{d^{\Omega(1)}}$ queries or queries of tolerance $d^{-F(\varepsilon)}$. In either case the cost is not polynomial in $d$.

```quote
Theorem 1.2 (CSQ lower bound of $\omega(\mathrm{OPT})$) .
There exists a function $F(\varepsilon)$ that goes to infinity as $\varepsilon\to 0$, such that for any $\varepsilon>0$ and any constant $\alpha\geq 1$, there exists a family of distributions with $\mathrm{OPT}\leq\varepsilon/\alpha$, under which any CSQ algorithm that can agnostically learn an arbitrary ReLU neuron with loss at most $\alpha\cdot\mathrm{OPT}+\varepsilon$ (as defined in Eq. 2) must use either $2^{d^{\Omega(1)}}$ queries or queries of tolerance $d^{-F(\varepsilon)}$.
```

> [!notation]
> - $F$ — the function in the lower bound that tends to infinity as its argument tends to zero.
> - $\mathsf{OPT}$ — the smallest squared risk of an arbitrary-bias ReLU neuron on the distribution.
> - $\varepsilon$ — the additive accuracy parameter.
> - $\alpha$ — the constant multiplicative approximation factor.

## Proof

In the source, the lower bound is proved in Section 4 by constructing a family of distributions whose optimal ReLU neuron has a very negative bias and showing that every correlational statistical query has small correlation with the target signal; the argument is not reproduced here.

## Remarks

- The source writes the ReLU as $\sigma(\langle x,w\rangle + b)$ and the optimal loss as `\mathrm{OPT}`; this note writes the activation as the ReLU, the bias as $c$, and the optimal loss as $\mathsf{OPT}$.
- The lower bound is for correlational statistical query algorithms; the source notes that many variants of gradient descent under the squared loss are captured by this model, and proves an upper bound for general statistical query algorithms in Theorem 1.1. It does not rule out all polynomial-time algorithms.
- The source calls the separation `\omega(\mathrm{OPT})`: achieving a constant factor requires tolerance $d^{-F(\varepsilon)}$ or exponentially many queries, where $F(\varepsilon)$ grows as $\varepsilon$ shrinks.
