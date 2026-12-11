---
type: result
summary: "In the fully synthetic loop over a vocabulary, the recursive model's distribution converges to the point mass on the token with the highest initial probability, with the probability of that token."
rigor: proved
kind: proposition
provenance: published
source: "[[seddik2024bad]]"
locator: "Proposition 1"
assumes: ["[[Fully synthetic training data]]"]
independent-of: [initialization, objective]
architectures: ["[[Transformers]]"]
shows: ["[[Model collapse (definition)]]"]
uses: ["[[Recursive training on generated data]]"]
about: "[[Model collapse]]"
review: draft
---

In the fully synthetic loop of [[Training a language model only on synthetic data collapses it to a point mass in about a sample's worth of generations]], the recursive model's distribution converges to a point mass, and where it lands is known: for every token $i$,

$$\mathbb{P}\Bigl(\lim_{m \to \infty} \bm{p}^{(m)} = \delta_i\Bigr) = p_i ,$$

the initial probability of the token. The limit is the point mass on the token that the first generation considered most likely. This formalizes both stages of [[Model collapse (definition)]]: in the early phase the probability of the unlikely tokens decreases as the distribution converges to the point mass, the tails disappear; after many generations all but one probability goes to zero, and all the randomness of the original distribution is lost.

> [!notation]
> - $\bm{p}^{(m)}$ — the conditional distribution of the language model at generation $m$.
> - $\delta_i$ — the point mass on token $i$.

```quote
#### Proposition 1 .

In the Fully Synthetic case, we have $\displaystyle{\mathbb{P}}\left(\lim_{m\to\infty}{\bm{p}}^{(m)}=\delta_{i}\right)=p_{i}$ for all $i\in[s]$.
```

## Proof

The source proves it in its Appendix B, as the absorbing distribution of the random walk on the simplex: the walk is absorbed at $\delta_i$ with the probability $p_i$ that the first generation's samples put on token $i$.

## Remarks

- The source presents this as formal support for the early and late collapse described by [[shamailov2023curse]]: the tails disappear first, and then all the randomness is lost.
- The result is about the statistical model of one context's conditional distribution, not about a trained network; the same caveat as [[Training a language model only on synthetic data collapses it to a point mass in about a sample's worth of generations]] applies.
