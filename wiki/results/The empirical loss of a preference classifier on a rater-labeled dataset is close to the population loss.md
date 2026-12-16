---
type: result
summary: For a preference classifier on a dataset of m raters with n examples each, the gap between population and empirical loss is bounded by a term that does not vanish as n grows and vanishes as m grows.
rigor: proved
kind: proposition
provenance: published
source: "[[barreto2025capturing]]"
locator: "Proposition 1"
assumes: ["[[Each context and response pair is shown to one randomly drawn user]]", "[[The user of each block draws its own contexts and response pairs independently]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
review: draft
---

Under [[Each context and response pair is shown to one randomly drawn user]] and under [[The user of each block draws its own contexts and response pairs independently]], let $S$ be the dataset of $m$ user blocks with $n$ examples each, $L_{\mathcal{D}}(c)$ the population preference loss of a [[Bradley-Terry model of preferences|preference classifier]] $c$ and $L_S(c)$ its empirical loss on $S$. Then for any $c$ in the classifier class, any $m > 0$, any $n > 0$ and any $\delta \in (0,1]$, with probability at least $1-\delta$,

$$\left|L_{\mathcal{D}}(c)-L_{S}(c)\right|\leq\frac{1}{3m}\left[g+\sqrt{g^{2}+18gm\left(\frac{1}{n}\mathbb{E}[\mathbb{V}(\ell_{c}\mid u)]+\mathbb{V}(\mathbb{E}[\ell_{c}\mid u])\right)}\right],$$

where $g = \log(2/\delta)$ and $u$ is a user drawn from the population. The bound does not go to zero as the number of examples per rater $n$ tends to infinity with the number of raters $m$ fixed: there is an irreducible error that more examples per rater cannot remove. It goes to zero as $m$ tends to infinity at rate $O(1/\sqrt{m})$, whatever $n$ is, and the right-hand side is minimized at $n=1$ and $m$ as large as the budget of examples allows: with a fixed budget of preference examples the analysis suggests sampling as many raters as examples.

> [!notation]
> - $u$ — a user drawn from the population: the random user of a block, whose loss the variances are taken over. The source writes the drawn user `H`; this note writes it $u$ because the wiki reserves $H$ for the Hessian.
> - $\mathbb{V}$ — the variance of a random variable, as the source writes it; the wiki writes it $\operatorname{Var}$.
> - $g$ — the confidence term of the bound, $g = \log(2/\delta)$.
> - $\delta$ — the probability with which the bound may fail.
> - $c$ — a preference classifier: a function of the context and the two responses with values in $[0,1]$, read as the probability that the first response is preferred. The wiki's [[Direct preference optimization]] uses $c$ for its KL coefficient.

```quote
For any $c\in\mathcal{C}$, $m>0$, $n>0$, and $\delta\in(0,1]$, we have with probability at least $1-\delta$, $$\left|L_{\mathcal{D}}(c)-L_{S}(c)\right|\leq\frac{1}{3m}\left[g+\sqrt{g^{2}+18gm\left(\dfrac{1}{n}\mathbb{E}[\mathbb{V}(\ell_{c}|H)]+\mathbb{V}(\mathbb{E}[\ell_{c}|H])\right)}\right],$$ where $g\coloneq\ln(2/\delta)$. [...] as the number of examples per rater $n$ tends to $\infty$, $\epsilon$ approaches a constant. On closer inspection this makes intuitive sense: with a fixed number of raters $m$, there is an irreducible error that cannot be fully eliminated even if we collect an infinite number of examples $n$ per rater. In contrast, $\epsilon\rightarrow 0$ as $m\rightarrow\infty$, regardless of $n$, at a rate of $O(1/\sqrt{m})$. [...] The right-hand side of our bound (3) is minimised when $n=1$ and $m=k$, which suggests we should sample as many raters from $\mathcal{H}$ as training examples (with replacement).
```

## Proof

The source proves it in Appendix A.1: it writes the gap as a sum over the $m$ blocks, applies Bernstein's inequality to the block averages (the loss is bounded in $[0,1]$ after the logarithm is capped), splits the variance of a block average by the law of total variance into the mean within-user variance over $n$ and the variance of the per-user mean loss, and solves the resulting quadratic inequality in the gap.

## Remarks

- The source writes the loss as `L_{\mathcal{D}}` and `L_{S}` and the variance as `\mathbb{V}`; this note keeps the source's letters and declares them, because the wiki reserves $L$ for the depth and writes the variance $\operatorname{Var}$. The source writes the natural logarithm `\ln`; this note writes $\log$, the wiki's spelling.
- The source caps the logarithm of the loss so that every per-example loss lies in $[0,1]$, which is what makes Bernstein's inequality apply; the cap is large enough that it does not change the loss in practice (Section 3).
- The bound is on the preference-classification loss of one classifier, not on the downstream policy or language model; the empirical minimizer over a class is covered by [[The empirical minimizer of a user-aware classifier class is close to the best in the class]].
- The bound treats the number of raters $m$ and the examples per rater $n$ as the only knobs of the dataset; it says nothing about which users are drawn, only that they are drawn independently per block.