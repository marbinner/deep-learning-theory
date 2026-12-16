---
type: result
summary: The empirical minimizer of a user-aware classifier class has population loss at most the best in-class population loss plus a bound with the log covering number of the class in place of the confidence term.
rigor: proved
kind: proposition
provenance: published
source: "[[barreto2025capturing]]"
locator: "Proposition 2"
assumes: ["[[Each context and response pair is shown to one randomly drawn user]]", "[[The user of each block draws its own contexts and response pairs independently]]"]
independent-of: [initialization, objective, algorithm, regime]
review: draft
---

Under the same two conditions as [[The empirical loss of a preference classifier on a rater-labeled dataset is close to the population loss]], let $\mathcal{C}$ be a class of [[Bradley-Terry model of preferences|rater-aware classifiers]], $c^\star$ the minimizer of the population loss $L_{\mathcal{D}}$ in $\mathcal{C}$ and $\tilde c^\star$ the empirical minimizer of $L_S$ in $\mathcal{C}$, on a dataset $S$ of $m$ user blocks with $n$ examples each. Then for any $m, n > 0$ and any $\delta \in (0,1]$, with probability at least $1-\delta$,

$$L_{\mathcal{D}}(\tilde c^\star)\leq L_{\mathcal{D}}(c^\star)+2\inf_{\alpha}\left[\frac{1}{3m}\left(g_{\alpha}+\sqrt{g_{\alpha}^{2}+18mg_{\alpha}\left(\frac{1}{n}\mathbb{E}[\mathbb{V}(\mathrm{L}_{\mathcal{C}}\mid u)]+\mathbb{V}(\mathbb{E}[\mathrm{L}_{\mathcal{C}}\mid u])\right)}\right)+2\alpha\right],$$

where $g_{\alpha} = \log(2\lvert\mathcal{C}_{\alpha}\rvert/\delta)$ and $\lvert\mathcal{C}_{\alpha}\rvert$ is the covering number of the class: the size of the smallest set of classifiers whose losses are within $\alpha$ of every classifier's loss. The bound grows with the logarithm of the covering number, so the class can grow substantially without a high cost in raters or examples; the source shows $\lvert\mathcal{C}_{\alpha}\rvert \leq (1/\alpha)^{\lvert\mathcal{H}\rvert\lvert\mathcal{X}\rvert\lvert\mathcal{Y}\rvert^{2}}$ for a finite input and response space (Proposition 3 of the source). Replacing a user-agnostic class by a user-aware one can lower the best in-class population loss when users disagree, at the price of a larger covering number.

> [!notation]
> - $u$ — a user drawn from the population: the random user of a block, whose loss the variances are taken over. The source writes the drawn user `H`; this note writes it $u$ because the wiki reserves $H$ for the Hessian.
> - $\mathcal{C}_{\alpha}$ — the covering set of the classifier class at resolution $\alpha$: the smallest set of classifiers such that every classifier's loss is within $\alpha$ of some member's loss; the class itself is written $\mathcal{C}$, and its covering number $\lvert\mathcal{C}_{\alpha}\rvert$ is the size of the set.
> - $\mathrm{L}_{\mathcal{C}}$ — the loss of the classifier of the class with the largest per-example loss variance. The source writes it `\ell_{\mathcal{C}}`; the wiki reserves $\ell$ for the loss on one example.
> - $g_{\alpha}$ — the confidence term of the bound, $g_{\alpha} = \log(2\lvert\mathcal{C}_{\alpha}\rvert/\delta)$.
> - $\delta$ — the probability with which the bound may fail.
> - $c$ — a preference classifier: a function of the context and the two responses with values in $[0,1]$, read as the probability that the first response is preferred. The wiki's [[Direct preference optimization]] uses $c$ for its KL coefficient.

```quote
For any $m,n>0$ and any $\delta\in(0,1]$, we have with probability at least $1-\delta$ that $$L_{\mathcal{D}}(\tilde{c}^{*})\leq L_{\mathcal{D}}(c^{*})+2\inf_{\alpha}\left[\frac{1}{3m}\left(g_{\alpha}+\sqrt{g_{\alpha}^{2}+18mg_{\alpha}\left(\dfrac{1}{n}\mathbb{E}[\mathbb{V}(\ell_{\mathcal{C}}|H)]+\mathbb{V}(\mathbb{E}[\ell_{\mathcal{C}}|H])\right)}\right)+2\alpha\right],$$ where $g_{\alpha}\coloneq\ln\left(2|\mathcal{C}_{\alpha}|/\delta\right)$. [...] Fortunately the bound grows with $\ln(|\mathcal{C}_{\alpha}|)$, which means that we can afford to substantially increase the "size" of $\mathcal{C}$ without incurring too high a cost in terms of the number $m$ of raters and the number $n$ of training examples per rater needed. [...] adopting a set $\mathcal{C}$ of classifiers that distinguish between users may be highly beneficial when users disagree with each other, as the decrease in the optimal generalisation error $L_{\mathcal{D}}(c^{*})$ can be substantial.
```

## Proof

The source proves it in Appendix A.1: it bounds the excess population loss of the empirical minimizer by twice the uniform gap over the class, applies the covering argument at resolution $\alpha$ to replace the confidence term of [[The empirical loss of a preference classifier on a rater-labeled dataset is close to the population loss]] by the log covering number, and optimizes over $\alpha$.

## Remarks

- The source writes the natural logarithm `\ln` and the variance `\mathbb{V}`; this note writes $\log$ and declares $\mathbb{V}$, as in [[The empirical loss of a preference classifier on a rater-labeled dataset is close to the population loss]].
- The bound is for the empirical minimizer of a fixed class; it does not say how the class should be built, and the source's own architecture for it is the [[Reward-feature model]].
- The covering number of a user-aware class is at least that of the user-agnostic class it contains, so the bound charges user-awareness with its cost; the source argues that when users disagree the lower optimal population loss can outweigh it (Section 3).