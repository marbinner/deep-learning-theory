---
type: result
summary: On synthetic biographies, an imbalanced individual-occurrence distribution shortens the plateau before knowledge emerges, with the optimal inverse-power-law exponent between 0.6 and 0.8; too much imbalance overfits.
rigor: empirical
provenance: published
source: "[[zucchet2025facts]]"
locator: "Section 3.1, Figure 4"
assumes: ["[[Synthetic biographies of sampled individuals]]", "[[Autoregressive next-token objective]]"]
about: ["[[Conflicting accounts in pretraining]]"]
unreported: ["target", "initialization", "algorithm", "regime"]
models: []
architectures: ["[[Transformers]]"]
shows: ["[[Hallucination]]"]
review: draft
---

On synthetic biographies trained by next-token prediction, making the frequency of individuals imbalanced — sampling the individuals of a corpus of $N$ with probability proportional to a rank power law with exponent $\alpha$ — shortens the plateau phase that precedes the emergence of knowledge, and the length of that plateau scales with the frequency of the most prevalent individuals. The knowledge-acquisition phase that follows, in contrast, is set by the least frequent individuals, so an excessively imbalanced distribution overfits: the exponent $\alpha$ that minimizes the plateau length lies between 0.6 and 0.8 irrespective of the population size, and the plateau itself grows with the number of individuals.

```quote
To empirically test this intuition, we modify the individual occurrence probability to follow an inverse power law with exponent $\alpha$. [...] As expected, increasing $\alpha$ reduces the plateau length. However, excessive increases are detrimental, likely due to overfitting. We find that the optimal $\alpha$ minimizing plateau length lies between $0.6$ and $0.8$, irrespective of the population size, while the plateau length itself increases with the total number of individuals.
```

> [!notation]
> - $\alpha$ — the exponent of the inverse power law of individual occurrences; $\alpha = 0$ is uniform, $\alpha = 1$ is Zipf.

## Method

An 8-layer decoder-only transformer with 44M non-embedding parameters, AdamW and a cosine schedule without warm-up, trained on biographies of a population of individuals with occurrence probabilities proportional to $i^{-\alpha}$; the plateau-length panel of Figure 4 fixes the total training budget at 16k steps while the population size varies, and the sweep also runs budgets of 8k and 32k steps. Each curve is a single seed: only the three-phase curves of Figure 2 average 5 seeds. The plateau length is measured as the number of steps until the attribute loss leaves the no-knowledge baseline.

## Remarks

- The result is about when individual-specific knowledge is learned, not about which of two contradictory accounts of one individual wins: the biographies in the corpus give one answer per attribute, and the paper does not train on two conflicting biographies of the same individual.
- The trade-off the paper reports — imbalance speeds the plateau and slows the final knowledge, uniformity does the reverse — is measured on the attribute loss over the whole population; it says nothing about which individuals are learned first beyond the frequency effect.
- The paper connects the speed-up to a signal-to-noise account of repetition strengthening correlations between tokens, but the connection is argued, not measured.