---
type: result
summary: "In the partially synthetic loop, where every generation is trained on real samples plus synthetic samples of the previous model, the expected deviation of the m-th generation from the first is bounded independently of the generation."
rigor: proved
kind: theorem
provenance: published
source: "[[seddik2024bad]]"
locator: "Theorems 2 and 3"
assumes: ["[[Recursive training on generated data]]"]
independent-of: [initialization, objective]
architectures: ["[[Transformers]]"]
shows: ["[[Model collapse (definition)]]"]
quantity: []
uses: ["[[Recursive training on generated data]]"]
about: "[[Model collapse]]"
review: draft
---

Let every generation of the recursive process be trained on a mixture of $N$ real samples and $n$ synthetic samples drawn from the previous generation's model, the partially synthetic setting. Then the expected sum of squared probabilities $S_{m+1}$ of the $(m+1)$-th generation is given in closed form, and when $n \ll N$ it stays close to its initial value $S_0$: the real data dominate and the model does not drift towards a point mass. Sharper, the expected $\ell_1$ deviation of the $m$-th generation's distribution from the first is bounded, for $m \ge 2$, independently of $m$, by

$$\mathbb{E}\lVert \bm{p}^{(m)} - \bm{p}^{(1)} \rVert_1 < \frac{1}{N}\sqrt{\frac{\pi n}{2}}\, G_n(s) ,$$

with $G_n(s)$ a function of the vocabulary size $s$ and the synthetic sample size $n$ that is $C_1 s\, \mathrm{e}^{C_0 n / 2\mathrm{e}}$ when $n$ is small compared with $s$. The bound is independent of the generation, so the deviation does not grow with the number of generations; and it is small when $n$ is logarithmic in $s$: to keep the distribution $\varepsilon$-close to the first, the source's estimate is $n \le 2\pi \mathrm{e}^{-2} \min[s - 2, \log(\sqrt{2}\pi N \varepsilon / 6 \mathrm{e} s)]$, so the synthetic samples must be exponentially fewer than the real ones.

> [!notation]
> - $N$ — the number of real samples every generation is trained on.
> - $s$ — the number of tokens in the vocabulary.
> - $\bm{p}^{(m)}$ — the conditional distribution of the language model at generation $m$.
> - $G_n(s)$ — the function of the vocabulary size and the synthetic sample size that bounds the deviation, in the source's Theorem 3.
> - $C_0$, $C_1$ — the constants the source's bound uses, $C_0 = \mathrm{e}^3 / 2\pi$ and $C_1 = 6\mathrm{e} / \pi^{3/2}$.
> - $\varepsilon$ — the closeness the deviation is kept below.

```quote
Theorem 3 (Model Deviation) .

Consider the Partially Synthetic setting and
define

$\displaystyle G_{n}(s):=\begin{cases}C_{1}se^{\frac{C_{0}n}{2e}}&\text{if}\quad\frac{C_{0}}{e}n+2\leq s;\\
C_{1}s\left(\frac{C_{0}n}{s}\right)^{s/2}&\text{if}\quad\frac{C_{0}}{4}n+2\leq s<\frac{C_{0}}{e}n+2;\\
(2^{s}-2)&\text{if}\quad s<\frac{C_{0}}{4}n+2,\end{cases}$

(10)

where $C_{0}=\frac{e^{3}}{2\pi}\approx 3.19$ and $C_{1}=\frac{6e}{\pi^{3/2}}\approx 2.93$, and $s$ is the vocabulary size.
Then, for $m\geq 2$,

$$\mathbb{E}\|{\bm{p}}^{(m)}-{\bm{p}}^{(1)}\|_{1}<\frac{1}{N}\sqrt{\frac{\pi n}{2}}G_{n}(s).$$
```

## Proof

The source proves both theorems in its Appendix B. Theorem 2 is a recursion on $S_m$ from the mixture of real and synthetic samples; Theorem 3 bounds the $\ell_1$ deviation by a concentration inequality the source cites (Mardia et al., 2020) applied to the synthetic samples, and the bound is independent of $m$ because the deviation from the first generation does not compound once real data are mixed in.

## Remarks

- The condition is on the amounts of data, not on the model: the bound holds for any model whose output distribution is the empirical mixture described, with no functional approximation error assumed.
- The source reads the bound as a design rule: the amount of synthetic data should be exponentially smaller than the real data to keep the distribution close, and its simulations show the dispersion stays relatively constant while the drift increases with $n$.
- This is the positive counterpart of [[Training a language model only on synthetic data collapses it to a point mass in about a sample's worth of generations]]: mixing real data at every generation keeps the model close to the truth, where the fully synthetic loop collapses.
